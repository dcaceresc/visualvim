use crate::core::{
    dap,
    platform::{Group, tools},
    workspace,
};
use crate::i18n::tr;
use std::{
    collections::{HashSet, VecDeque},
    io::{self, BufRead, BufReader, Read},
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

#[derive(Clone, Copy, Default, PartialEq)]
pub struct Session {
    pub action: Option<Action>,
    pub building: bool,
    pub paused: bool,
    pub stopping: bool,
}

impl Session {
    pub fn attached(self) -> bool {
        matches!(self.action, Some(Action::Attach(_)))
    }
}

#[derive(Clone, Debug)]
pub struct Task {
    pub target: PathBuf,
    pub configuration: &'static str,
    pub profile: Option<String>,
    pub action: Action,
}

impl Task {
    fn command(&self, dotnet: &Path, build: bool) -> Command {
        let mut cmd = Command::new(dotnet);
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

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Location {
    pub file: PathBuf,
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, PartialEq, Eq, Hash)]
pub struct Diagnostic {
    pub warning: bool,
    pub code: String,
    pub message: String,
    pub source: String,
    pub location: Option<Location>,
}

fn diagnostic(root: &Path, text: &str) -> Option<Diagnostic> {
    // A drive letter and the diagnostic message can each contain a colon.
    for (index, _) in text.match_indices(':') {
        let Some((kind, code)) = text[..index].trim_end().rsplit_once(char::is_whitespace) else {
            continue;
        };
        if code.is_empty()
            || !code.bytes().all(|b| b.is_ascii_alphanumeric())
            || !code.ends_with(|c: char| c.is_ascii_digit())
        {
            continue;
        }
        let (origin, severity) = kind.trim_end().rsplit_once(':').unwrap_or(("", kind));
        let warning = match severity.trim().to_lowercase().as_str() {
            "error" | "fatal error" | "error fatal" => false,
            "warning" | "advertencia" | "aviso" => true,
            _ => continue,
        };
        let source = origin.trim();
        let location = source.strip_suffix(')').and_then(|prefix| {
            let (file, coords) = prefix.rsplit_once('(')?;
            let mut fields = coords.split(',');
            let line = fields.next()?.trim().parse().ok()?;
            let column = fields.next().unwrap_or("1").trim().parse().ok()?;
            let file = workspace::project_path(root, file.trim());
            (line > 0 && file.is_file()).then_some(Location { file, line, column })
        });
        let detail = text[index + 1..].trim();
        let message = detail
            .rsplit_once(" [")
            .filter(|(_, project)| project.ends_with(']') && project.contains("proj"))
            .map_or(detail, |(msg, _)| msg);
        return Some(Diagnostic {
            warning,
            code: code.into(),
            message: message.into(),
            source: source.into(),
            location,
        });
    }
    None
}

#[derive(Debug)]
pub struct Entry {
    pub text: String,
    pub diagnostic: Option<Arc<Diagnostic>>,
    pub stderr: bool,
}

#[derive(Default)]
pub struct Output {
    pub debug: dap::View,
    pub lines: VecDeque<Entry>,
    pub problems: Vec<Arc<Diagnostic>>,
    seen: HashSet<Arc<Diagnostic>>,
    pub errors: usize,
    pub phase: String,
    pub building: bool,
    pub changed: bool,
}

impl Output {
    fn push(&mut self, entry: Entry) {
        if let Some(d) = &entry.diagnostic
            && self.problems.len() < LIMIT
            && self.seen.insert(d.clone())
        {
            self.errors += usize::from(!d.warning);
            self.problems.push(d.clone());
        }
        if self.lines.len() == LIMIT {
            self.lines.pop_front();
        }
        self.lines.push_back(entry);
        self.changed = true;
    }
    pub fn note(&mut self, text: String) {
        self.push(Entry {
            text,
            diagnostic: None,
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
            let diagnostic = if build {
                diagnostic(&root, &text).map(Arc::new)
            } else {
                None
            };
            out.lock().unwrap().push(Entry {
                text,
                diagnostic,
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
        log.building = build;
        log.phase(if build {
            tr("Compilando")
        } else {
            tr("Iniciando")
        });
        log.note(format!("$ dotnet {args}"));
    }
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let (mut child, group) = Group::spawn(&mut cmd)?;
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
        log.note(format!("PID {} · {}", child.id(), root.display()));
        if !build {
            log.phase(tr("En ejecución"));
        }
    }
    let mut deadline = None;
    let status = loop {
        let result = child.try_wait()?;
        // A launcher can exit before its children. Only signal our own process group.
        if let Some(status) = result
            && group.is_empty()?
        {
            break status;
        }
        if deadline.is_none() && (stop.load(Ordering::Relaxed) || result.is_some()) {
            out.lock().unwrap().phase(tr("Deteniendo"));
            group.interrupt();
            deadline = Some(Instant::now() + Duration::from_secs(3));
        }
        if deadline.is_some_and(|t| Instant::now() >= t) {
            group.kill()?;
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
    pub points: dap::Points,
}

impl Runner {
    pub fn debugging(&self) -> bool {
        self.active()
            && self
                .last
                .as_ref()
                .is_some_and(|t| matches!(t.action, Action::Debug | Action::Attach(_)))
    }
    pub fn control(&mut self, control: dap::Control) {
        if self.debugging() {
            self.output
                .lock()
                .unwrap()
                .debug
                .commands
                .push_back(control);
        }
    }
    pub fn session(&self) -> Session {
        let out = self.output.lock().unwrap();
        Session {
            action: self
                .last
                .as_ref()
                .filter(|_| self.active())
                .map(|t| t.action),
            building: self.active() && out.building,
            paused: self.debugging() && out.debug.paused,
            stopping: self
                .job
                .as_ref()
                .is_some_and(|job| job.stop.load(Ordering::Relaxed)),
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
        out.lock().unwrap().building = !matches!(task.action, Action::Attach(_));
        let stop = Arc::new(AtomicBool::new(false));
        let cancel = stop.clone();
        let debugging = matches!(task.action, Action::Debug | Action::Attach(_));
        if debugging {
            out.lock()
                .unwrap()
                .debug
                .commands
                .push_back(dap::Control::Breakpoints(self.points.clone()));
        }
        let worker = thread::spawn(move || {
            let result = if matches!(task.action, Action::Attach(_)) {
                dap::run(&task, &out, &cancel)
            } else {
                tools::resolve("dotnet").and_then(|dotnet| {
                    let status = execute(task.command(&dotnet, true), true, &out, &cancel)?;
                    if !status.success()
                        || cancel.load(Ordering::Relaxed)
                        || task.action == Action::Build
                    {
                        return Ok(status);
                    }
                    if debugging {
                        dap::run(&task, &out, &cancel)
                    } else {
                        execute(task.command(&dotnet, false), false, &out, &cancel)
                    }
                })
            };
            let mut log = out.lock().unwrap();
            if debugging {
                log.debug.paused = false;
                log.debug.cursor = Some(dap::Cursor::Restore);
                log.debug.verified = Some(Default::default());
            }
            let summary = if cancel.load(Ordering::Relaxed) {
                if matches!(task.action, Action::Attach(_)) {
                    tr("Desconectado")
                } else {
                    tr("Detenido")
                }
                .to_owned()
            } else {
                match result {
                    Ok(status) if status.success() => tr("Finalizado · 0").into(),
                    Ok(status) => tr_format!("Falló · {status}", "Failed · {status}"),
                    Err(err) => tr_format!("Error de proceso · {err}", "Process error · {err}"),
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
        let run = task.command(Path::new("dotnet"), false);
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
                .command(Path::new("dotnet"), true)
                .get_args()
                .any(|a| a == "--launch-profile")
        );
    }

    #[test]
    fn parse_msbuild_diagnostic_with_spaces_and_parentheses() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("Example (2).cs");
        std::fs::write(&file, "").unwrap();
        let line = "Example (2).cs(12,3): error CS1002: ; expected [Api.csproj]";
        assert_eq!(
            diagnostic(dir.path(), line).unwrap().location,
            Some(Location {
                file,
                line: 12,
                column: 3
            })
        );
        assert_eq!(diagnostic(dir.path(), "unrelated output"), None);
    }

    #[test]
    fn msbuild_warnings_and_unlocated_errors_keep_the_raw_log() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("Prueba.cs"), "").unwrap();
        let warning = "Prueba.cs(9,10): advertencia CS1030: texto: adicional [Demo.csproj]";
        let input =
            format!("{warning}\nCSC : error CS2008: No source files specified.\n{warning}\n");
        let output = Shared::default();
        capture(
            std::io::Cursor::new(input),
            output.clone(),
            dir.path().to_owned(),
            false,
            true,
        )
        .join()
        .unwrap();
        let mut out = output.lock().unwrap();
        assert_eq!(out.lines.len(), 3);
        assert_eq!(out.lines[2].text, warning);
        assert_eq!(out.errors, 1);
        assert_eq!(out.problems.len(), 2);
        let d = &out.problems[0];
        assert!(d.warning);
        assert_eq!(d.message, "texto: adicional");
        assert_eq!(d.location.as_ref().unwrap().column, 10);
        assert!(out.problems[1].location.is_none());
        for _ in 0..LIMIT {
            out.note("log".into());
        }
        assert_eq!(out.problems.len(), 2);
        let d = diagnostic(dir.path(), "Prueba.cs(7): warning CS0168: unused").unwrap();
        assert!(d.warning);
        assert_eq!(d.location.unwrap().column, 1);
        assert!(diagnostic(dir.path(), "0 Warning(s)").is_none());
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

    #[cfg(unix)]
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
