use nix::{
    sys::signal::{Signal, killpg},
    unistd::Pid,
};
use std::{
    collections::VecDeque,
    io::{self, BufRead, BufReader, Read},
    os::unix::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, ExitStatus, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

const LIMIT: usize = 2000;
const LINE_BYTES: u64 = 8192;
const POLL: Duration = Duration::from_millis(40);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Build,
    Run,
    Watch,
    Debug,
    Attach(u32),
}

#[derive(Clone, Debug)]
pub struct Task {
    pub target: PathBuf,
    pub configuration: &'static str,
    pub profile: Option<String>,
    pub action: Action,
}

impl Task {
    fn command(&self, build: bool) -> Command {
        let mut cmd = Command::new("dotnet");
        cmd.current_dir(self.target.parent().unwrap())
            .env("DOTNET_NOLOGO", "1")
            .env("DOTNET_CLI_TELEMETRY_OPTOUT", "1")
            .env("DOTNET_WATCH_SUPPRESS_LAUNCH_BROWSER", "1")
            .env("MSBUILDDISABLENODEREUSE", "1")
            .env("UseSharedCompilation", "false")
            .env("NO_COLOR", "1")
            .env("MSBUILDTERMINALLOGGER", "off");
        if build {
            cmd.arg("build")
                .arg(&self.target)
                .arg("--disable-build-servers");
        } else {
            if self.action == Action::Watch {
                cmd.args(["watch", "--non-interactive", "--project"])
                    .arg(&self.target)
                    .arg("run");
            } else {
                cmd.args(["run", "--no-build", "--project"])
                    .arg(&self.target);
            }
            if let Some(profile) = &self.profile {
                cmd.arg("--launch-profile").arg(profile);
            } else {
                cmd.arg("--no-launch-profile");
            }
        }
        cmd.arg("--configuration").arg(self.configuration);
        cmd
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Location {
    pub file: PathBuf,
    pub line: usize,
    pub column: usize,
}

fn location(root: &Path, text: &str) -> Option<Location> {
    // Standard MSBuild diagnostic: file(line,column): error CODE: message [project]
    let (prefix, detail) = text.split_once("):")?;
    if !detail.trim_start().starts_with("error") {
        return None;
    }
    let (file, coords) = prefix.rsplit_once('(')?;
    let mut fields = coords.split(',');
    let line = fields.next()?.parse().ok()?;
    let column = fields.next().unwrap_or("1").parse().ok()?;
    let file = root.join(file.trim().replace('\\', "/"));
    (line > 0 && file.is_file()).then_some(Location { file, line, column })
}

#[derive(Debug)]
pub struct Entry {
    pub text: String,
    pub error: Option<Location>,
    pub stderr: bool,
}

#[derive(Default)]
pub struct Output {
    pub debug: crate::dap::View,
    pub lines: VecDeque<Entry>,
    pub phase: String,
    pub changed: bool,
}

impl Output {
    fn push(&mut self, entry: Entry) {
        if self.lines.len() == LIMIT {
            self.lines.pop_front();
        }
        self.lines.push_back(entry);
        self.changed = true;
    }
    pub fn note(&mut self, text: String) {
        self.push(Entry {
            text,
            error: None,
            stderr: false,
        });
    }
    pub fn phase(&mut self, s: &str) {
        self.phase = s.into();
        self.changed = true;
    }
}

pub type Shared = Arc<Mutex<Output>>;

fn capture(
    pipe: impl Read + Send + 'static,
    out: Shared,
    root: PathBuf,
    stderr: bool,
    build: bool,
) -> JoinHandle<()> {
    thread::spawn(move || {
        let mut reader = BufReader::new(pipe);
        let mut bytes = Vec::new();
        loop {
            bytes.clear();
            // Also bound output from tools that never emit a newline.
            match reader
                .by_ref()
                .take(LINE_BYTES)
                .read_until(b'\n', &mut bytes)
            {
                Ok(0) | Err(_) => break,
                _ => {}
            }
            let mut text = String::from_utf8_lossy(&bytes)
                .trim_end()
                .replace('\t', "    ");
            text.retain(|c| !c.is_control());
            let error = if build { location(&root, &text) } else { None };
            out.lock().unwrap().push(Entry {
                text,
                error,
                stderr,
            });
        }
    })
}

fn execute(
    mut cmd: Command,
    build: bool,
    out: &Shared,
    stop: &AtomicBool,
) -> io::Result<ExitStatus> {
    let root = cmd.get_current_dir().unwrap().to_owned();
    let args = cmd
        .get_args()
        .map(|s| s.to_string_lossy())
        .collect::<Vec<_>>()
        .join(" ");
    {
        let mut log = out.lock().unwrap();
        log.phase(if build { "Compilando" } else { "Iniciando" });
        log.note(format!("$ dotnet {args}"));
    }
    let mut child = cmd
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let group = Pid::from_raw(child.id() as i32);
    let diagnostics = build || cmd.get_args().next().is_some_and(|s| s == "watch");
    let stdout = capture(
        child.stdout.take().unwrap(),
        out.clone(),
        root.clone(),
        false,
        diagnostics,
    );
    let stderr = capture(
        child.stderr.take().unwrap(),
        out.clone(),
        root.clone(),
        true,
        diagnostics,
    );
    {
        let mut log = out.lock().unwrap();
        log.note(format!("PID {group} · {}", root.display()));
        if !build {
            log.phase("En ejecución");
        }
    }
    let mut deadline = None;
    let status = loop {
        let result = child.try_wait()?;
        // A launcher can exit before its children. Only signal our own process group.
        if let Some(status) = result
            && killpg(group, None).is_err()
        {
            break status;
        }
        if deadline.is_none() && (stop.load(Ordering::Relaxed) || result.is_some()) {
            out.lock().unwrap().phase("Deteniendo");
            let _ = killpg(group, Signal::SIGINT);
            deadline = Some(Instant::now() + Duration::from_secs(3));
        }
        if deadline.is_some_and(|t| Instant::now() >= t) {
            let _ = killpg(group, Signal::SIGKILL);
            break child.wait()?;
        }
        thread::sleep(POLL);
    };
    // A detached process may still hold a duplicated pipe. Never block shutdown on it.
    let until = Instant::now() + Duration::from_millis(300);
    while (!stdout.is_finished() || !stderr.is_finished()) && Instant::now() < until {
        thread::sleep(Duration::from_millis(5));
    }
    out.lock().unwrap().note(format!("dotnet · {status}"));
    Ok(status)
}

struct Job {
    stop: Arc<AtomicBool>,
    worker: JoinHandle<()>,
}
#[derive(Default)]
pub struct Runner {
    pub output: Shared,
    pub last: Option<Task>,
    job: Option<Job>,
    next: Option<Task>,
    pub points: crate::dap::Points,
}

impl Runner {
    pub fn debugging(&self) -> bool {
        self.active()
            && self
                .last
                .as_ref()
                .is_some_and(|t| matches!(t.action, Action::Debug | Action::Attach(_)))
    }
    pub fn control(&mut self, control: crate::dap::Control) {
        if self.debugging() {
            self.output
                .lock()
                .unwrap()
                .debug
                .commands
                .push_back(control);
        }
    }
    pub fn active(&self) -> bool {
        self.job.is_some()
    }
    pub fn start(&mut self, task: Task) {
        if self.active() {
            self.stop();
            self.next = Some(task);
            return;
        }
        self.last = Some(task.clone());
        self.output = Shared::default();
        let out = self.output.clone();
        let stop = Arc::new(AtomicBool::new(false));
        let cancel = stop.clone();
        let debugging = matches!(task.action, Action::Debug | Action::Attach(_));
        if debugging {
            out.lock()
                .unwrap()
                .debug
                .commands
                .push_back(crate::dap::Control::Breakpoints(self.points.clone()));
        }
        let worker = thread::spawn(move || {
            let result = if matches!(task.action, Action::Attach(_)) {
                crate::dap::run(&task, &out, &cancel)
            } else {
                execute(task.command(true), true, &out, &cancel).and_then(|status| {
                    if !status.success()
                        || cancel.load(Ordering::Relaxed)
                        || task.action == Action::Build
                    {
                        return Ok(status);
                    }
                    if debugging {
                        crate::dap::run(&task, &out, &cancel)
                    } else {
                        execute(task.command(false), false, &out, &cancel)
                    }
                })
            };
            let mut log = out.lock().unwrap();
            if debugging {
                log.debug.paused = false;
                log.debug.cursor = Some(crate::dap::Cursor::Restore);
            }
            let summary = if cancel.load(Ordering::Relaxed) {
                "Detenido".to_owned()
            } else {
                match result {
                    Ok(status) if status.success() => "Finalizado · 0".into(),
                    Ok(status) => format!("Falló · {status}"),
                    Err(err) => format!("Error de proceso · {err}"),
                }
            };
            log.phase(&summary);
            log.note(summary);
        });
        self.job = Some(Job { worker, stop });
    }
    pub fn stop(&mut self) {
        self.next = None;
        if let Some(job) = &self.job {
            job.stop.store(true, Ordering::Relaxed);
        }
    }
    pub fn poll(&mut self) -> bool {
        if self
            .job
            .as_ref()
            .is_some_and(|job| job.worker.is_finished())
        {
            let _ = self.job.take().unwrap().worker.join();
            if let Some(task) = self.next.take() {
                self.start(task);
            }
            return true;
        }
        std::mem::take(&mut self.output.lock().unwrap().changed)
    }
}

impl Drop for Runner {
    fn drop(&mut self) {
        self.stop();
        if let Some(job) = self.job.take() {
            let _ = job.worker.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_keeps_profile_and_paths_as_separate_arguments() {
        let task = Task {
            target: "/work/My App/Api.csproj".into(),
            profile: Some("My Profile".into()),
            configuration: "Release",
            action: Action::Run,
        };
        let run = task.command(false);
        assert_eq!(run.get_current_dir(), Some(Path::new("/work/My App")));
        assert_eq!(
            run.get_args().collect::<Vec<_>>(),
            [
                "run",
                "--no-build",
                "--project",
                "/work/My App/Api.csproj",
                "--launch-profile",
                "My Profile",
                "--configuration",
                "Release"
            ]
        );
        assert!(
            !task
                .command(true)
                .get_args()
                .any(|a| a == "--launch-profile")
        );
    }

    #[test]
    fn parse_msbuild_diagnostic_with_spaces_and_parentheses() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("Example (2).cs");
        std::fs::write(&file, "").unwrap();
        let diagnostic = "Example (2).cs(12,3): error CS1002: ; expected [Api.csproj]";
        assert_eq!(
            location(dir.path(), diagnostic),
            Some(Location {
                file,
                line: 12,
                column: 3
            })
        );
        assert_eq!(location(dir.path(), "unrelated output"), None);
    }

    #[test]
    fn log_limit_and_streams() {
        let out = Shared::default();
        let input = "one\n".repeat(LIMIT + 42) + "last\n";
        capture(
            io::Cursor::new(input),
            out.clone(),
            PathBuf::new(),
            false,
            false,
        )
        .join()
        .unwrap();
        capture(
            io::Cursor::new("err\n"),
            out.clone(),
            PathBuf::new(),
            true,
            false,
        )
        .join()
        .unwrap();
        let guard = out.lock().unwrap();
        assert_eq!(guard.lines.len(), LIMIT);
        assert_eq!(guard.lines[LIMIT - 2].text, "last");
        assert!(guard.lines[LIMIT - 1].stderr);
    }

    #[test]
    fn stop_interrupts_owned_child_group() {
        let temp = tempfile::tempdir().unwrap();
        let mut cmd = Command::new("sh");
        cmd.current_dir(temp.path()).args([
            "-c",
            "trap 'echo stopped > result; exit 0' INT; echo ready; sleep 30",
        ]);
        let cancel = Arc::new(AtomicBool::new(false));
        let signal = cancel.clone();
        let out = Shared::default();
        let log = out.clone();
        let handle = thread::spawn(move || execute(cmd, false, &log, &signal));
        let deadline = Instant::now() + Duration::from_secs(2);
        while Instant::now() < deadline
            && !out.lock().unwrap().lines.iter().any(|l| l.text == "ready")
        {
            thread::sleep(POLL);
        }
        cancel.store(true, Ordering::Relaxed);
        assert!(handle.join().unwrap().unwrap().success());
        assert!(temp.path().join("result").exists());
    }
}
