use std::{
    io,
    mem::size_of,
    os::windows::{
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
        process::CommandExt,
    },
    process::{Child, Command},
    ptr::{null, null_mut},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::Duration,
};
use windows_sys::Win32::{
    Foundation::INVALID_HANDLE_VALUE,
    System::{Console::*, Diagnostics::ToolHelp::*, JobObjects::*, Threading::*},
};

static CLOSING: AtomicBool = AtomicBool::new(false);
static RESTORED: AtomicBool = AtomicBool::new(false);

unsafe extern "system" fn console_event(event: u32) -> i32 {
    if !matches!(
        event,
        CTRL_CLOSE_EVENT | CTRL_LOGOFF_EVENT | CTRL_SHUTDOWN_EVENT
    ) {
        return 0;
    }
    CLOSING.store(true, Ordering::Relaxed);
    // Windows can terminate the process as soon as this handler returns.
    for _ in 0..90 {
        if RESTORED.load(Ordering::Relaxed) {
            break;
        }
        thread::sleep(Duration::from_millis(50));
    }
    1
}

pub fn watch_close() -> io::Result<impl Fn() -> bool> {
    // The callback and both flags live for the entire process.
    check(unsafe { SetConsoleCtrlHandler(Some(console_event), 1) })?;
    Ok(|| CLOSING.load(Ordering::Relaxed))
}

pub fn terminal_restored() {
    RESTORED.store(true, Ordering::Relaxed);
}

fn check(ok: i32) -> io::Result<()> {
    if ok == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

pub struct Group {
    job: OwnedHandle,
    pid: u32,
}

impl Group {
    pub fn spawn(cmd: &mut Command) -> io::Result<(Child, Self)> {
        // Non-inheritable job. Closing our last handle cleans up all descendants.
        let job = unsafe {
            let raw = CreateJobObjectW(null(), null());
            if raw.is_null() {
                return Err(io::Error::last_os_error());
            }
            let job = OwnedHandle::from_raw_handle(raw);
            let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            check(SetInformationJobObject(
                raw,
                JobObjectExtendedLimitInformation,
                (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            ))?;
            job
        };
        // Assign before running any child code so even a fast launcher cannot
        // spawn descendants outside the job.
        let mut child = cmd
            .creation_flags(CREATE_NEW_PROCESS_GROUP | CREATE_SUSPENDED)
            .spawn()?;
        let pid = child.id();
        let assigned =
            check(unsafe { AssignProcessToJobObject(job.as_raw_handle(), child.as_raw_handle()) });
        if let Err(e) = assigned.and_then(|_| resume_primary(pid)) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(e);
        }
        Ok((child, Self { job, pid }))
    }

    pub fn is_empty(&self) -> io::Result<bool> {
        let mut info = JOBOBJECT_BASIC_ACCOUNTING_INFORMATION::default();
        // Query only our own job with an exactly sized output buffer.
        check(unsafe {
            QueryInformationJobObject(
                self.job.as_raw_handle(),
                JobObjectBasicAccountingInformation,
                (&mut info as *mut JOBOBJECT_BASIC_ACCOUNTING_INFORMATION).cast(),
                size_of::<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>() as u32,
                null_mut(),
            )
        })?;
        Ok(info.ActiveProcesses == 0)
    }

    pub fn interrupt(&self) {
        // A detached console may reject CTRL_BREAK. The runner enforces a deadline.
        unsafe {
            GenerateConsoleCtrlEvent(CTRL_BREAK_EVENT, self.pid);
        }
    }

    pub fn kill(&self) -> io::Result<()> {
        check(unsafe { TerminateJobObject(self.job.as_raw_handle(), 1) })
    }
}

// Command::spawn closes the primary thread handle. Reopen the suspended
// child's thread, verifying ownership again in case a thread ID was reused.
fn resume_primary(pid: u32) -> io::Result<()> {
    unsafe {
        let raw = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
        if raw == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }
        let snapshot = OwnedHandle::from_raw_handle(raw);
        let mut entry = THREADENTRY32 {
            dwSize: size_of::<THREADENTRY32>() as u32,
            ..Default::default()
        };
        check(Thread32First(snapshot.as_raw_handle(), &mut entry))?;
        loop {
            if entry.th32OwnerProcessID == pid {
                let raw = OpenThread(
                    THREAD_SUSPEND_RESUME | THREAD_QUERY_LIMITED_INFORMATION,
                    0,
                    entry.th32ThreadID,
                );
                if raw.is_null() {
                    return Err(io::Error::last_os_error());
                }
                let handle = OwnedHandle::from_raw_handle(raw);
                if GetProcessIdOfThread(handle.as_raw_handle()) == pid {
                    match ResumeThread(handle.as_raw_handle()) {
                        u32::MAX => return Err(io::Error::last_os_error()),
                        1 => return Ok(()),
                        _ => {}
                    }
                }
            }
            check(Thread32Next(snapshot.as_raw_handle(), &mut entry))?;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{env, fs, time::Instant};

    #[test]
    fn job_contains_descendants_after_launcher_exits() {
        const MARKER: &str = "VISUALVIM_TEST_JOB_DIR";
        if let Some(dir) = env::var_os(MARKER) {
            let dir = std::path::PathBuf::from(dir);
            if dir.join("launcher").exists() {
                fs::write(dir.join("ready"), "").unwrap();
                thread::sleep(Duration::from_secs(15));
            } else {
                fs::write(dir.join("launcher"), "").unwrap();
                // Deliberately leave the descendant for the owning job to stop.
                #[allow(clippy::zombie_processes)]
                Command::new(env::current_exe().unwrap())
                    .args(env::args_os().skip(1))
                    .spawn()
                    .unwrap();
            }
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let (mut launcher, group) = Group::spawn(
            Command::new(env::current_exe().unwrap())
                .env(MARKER, dir.path())
                .arg("job_contains_descendants_after_launcher_exits")
                .stdout(std::process::Stdio::null()),
        )
        .unwrap();
        assert!(launcher.wait().unwrap().success());
        let deadline = Instant::now() + Duration::from_secs(5);
        while !dir.path().join("ready").exists() {
            assert!(Instant::now() < deadline, "descendant did not start");
            thread::sleep(Duration::from_millis(20));
        }
        assert!(!group.is_empty().unwrap());
        group.kill().unwrap();
        while !group.is_empty().unwrap() {
            assert!(Instant::now() < deadline, "job did not stop");
            thread::sleep(Duration::from_millis(20));
        }
    }

    #[test]
    fn closing_job_stops_owned_process() {
        const MARKER: &str = "VISUALVIM_TEST_SLEEP";
        if env::var_os(MARKER).is_some() {
            thread::sleep(Duration::from_secs(15));
            return;
        }
        let (mut child, group) = Group::spawn(
            Command::new(env::current_exe().unwrap())
                .arg("closing_job_stops_owned_process")
                .env(MARKER, "1")
                .stdout(std::process::Stdio::null()),
        )
        .unwrap();
        assert!(child.try_wait().unwrap().is_none());
        drop(group);
        let deadline = Instant::now() + Duration::from_secs(3);
        while child.try_wait().unwrap().is_none() {
            assert!(Instant::now() < deadline, "child survived job closure");
            thread::sleep(Duration::from_millis(20));
        }
    }
}
