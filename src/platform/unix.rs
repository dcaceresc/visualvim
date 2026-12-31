use nix::{
    errno::Errno,
    sys::signal::{Signal, killpg},
    unistd::Pid,
};
use std::{
    io,
    os::unix::process::CommandExt,
    process::{Child, Command},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

pub fn watch_close() -> io::Result<impl Fn() -> bool> {
    let closing = Arc::new(AtomicBool::new(false));
    for signal in [signal_hook::consts::SIGHUP, signal_hook::consts::SIGTERM] {
        signal_hook::flag::register(signal, closing.clone())?;
    }
    Ok(move || closing.load(Ordering::Relaxed))
}

pub fn terminal_restored() {}

pub struct Group(Pid);

impl Group {
    pub fn spawn(cmd: &mut Command) -> io::Result<(Child, Self)> {
        let child = cmd.process_group(0).spawn()?;
        let group = Self(Pid::from_raw(child.id() as i32));
        Ok((child, group))
    }

    pub fn is_empty(&self) -> io::Result<bool> {
        match killpg(self.0, None) {
            Ok(()) => Ok(false),
            Err(Errno::ESRCH) => Ok(true),
            Err(e) => Err(e.into()),
        }
    }

    pub fn interrupt(&self) {
        let _ = killpg(self.0, Signal::SIGINT);
    }

    pub fn kill(&self) -> io::Result<()> {
        match killpg(self.0, Signal::SIGKILL) {
            Ok(()) | Err(Errno::ESRCH) => Ok(()),
            Err(e) => Err(e.into()),
        }
    }
}
