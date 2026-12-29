// Minimal DAP client. The adapter owns launch and attach. Neovim never spawns a debuggee.
use crate::runner::{Action, Shared, Task};
use nix::{
    sys::signal::{Signal, killpg},
    unistd::Pid,
};
use serde_json_lenient::{Value, from_str_lenient, json};
use std::{
    collections::{BTreeMap, VecDeque},
    env, fs,
    io::{self, BufRead, BufReader, Write},
    os::unix::process::CommandExt,
    path::PathBuf,
    process::{ChildStdin, Command, ExitStatus, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

pub type Points = BTreeMap<String, Vec<u64>>;
pub enum Control {
    Breakpoints(Points),
    Resume(&'static str),
}
pub enum Cursor {
    At(String, u64),
    Clear,
    Restore,
}
#[derive(Default)]
pub struct View {
    pub cursor: Option<Cursor>,
    pub paused: bool,
    pub stack: Vec<String>,
    pub locals: Vec<String>,
    pub commands: VecDeque<Control>,
}

fn adapter() -> PathBuf {
    if let Some(path) = env::var_os("VISUALVIM_NETCOREDBG") {
        return path.into();
    }
    if let Some(paths) = env::var_os("PATH") {
        for dir in env::split_paths(&paths) {
            let path = dir.join("netcoredbg");
            if path.is_absolute() && path.is_file() {
                return path;
            }
        }
    }
    // Reuse the binary if installed with the .NET global tool, without starting its server.
    if let Some(home) = env::var_os("HOME") {
        let dir = PathBuf::from(home).join(".dotnet/tools/.store/easydotnet");
        let arch = if cfg!(target_arch = "aarch64") {
            "linux-arm64"
        } else {
            "linux-x64"
        };
        let mut versions: Vec<_> = fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .collect();
        versions.sort();
        for version in versions.into_iter().rev() {
            let path = version
                .join("easydotnet")
                .join(version.file_name().unwrap())
                .join("tools/netcoredbg")
                .join(arch)
                .join("netcoredbg");
            if path.is_file() {
                return path;
            }
        }
    }
    "netcoredbg".into()
}

fn launch(task: &Task) -> io::Result<Value> {
    let dir = task.target.parent().unwrap();
    let result = Command::new("dotnet")
        .current_dir(dir)
        .arg("msbuild")
        .arg(&task.target)
        .args([
            "-nologo",
            "-getProperty:TargetPath,RunWorkingDirectory,RunArguments",
        ])
        .arg(format!("-property:Configuration={}", task.configuration))
        .output()?;
    let doc: Value = from_str_lenient(&String::from_utf8_lossy(&result.stdout))
        .map_err(|_| io::Error::other("No se pudo consultar TargetPath en MSBuild"))?;
    let props = &doc["Properties"];
    let file = props["TargetPath"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| io::Error::other("Falta TargetPath"))?;
    let assembly = dir.join(file);
    if !result.status.success() || !assembly.is_file() {
        return Err(io::Error::other(
            "Ensamblado no encontrado para la configuración elegida",
        ));
    }
    let mut profile = Value::Null;
    if let Some(name) = &task.profile {
        let raw = fs::read_to_string(dir.join("Properties/launchSettings.json"))?;
        let mut data: Value =
            from_str_lenient(raw.trim_start_matches('\u{feff}')).map_err(io::Error::other)?;
        profile = data["profiles"][name].take();
        if profile["commandName"] != "Project" {
            return Err(io::Error::other("Perfil de lanzamiento no válido"));
        }
    }
    let mut vars = json!({});
    if let Some(name) = &task.profile {
        vars["DOTNET_LAUNCH_PROFILE"] = json!(name);
    }
    if let Some(url) = profile["applicationUrl"].as_str() {
        vars["ASPNETCORE_URLS"] = json!(url);
    }
    if let Some(pairs) = profile["environmentVariables"].as_object() {
        for (k, v) in pairs {
            if v.is_string() {
                vars[k] = v.clone();
            }
        }
    }
    let cwd = dir.join(
        profile["workingDirectory"]
            .as_str()
            .or_else(|| props["RunWorkingDirectory"].as_str())
            .unwrap_or(""),
    );
    let args = profile["commandLineArgs"]
        .as_str()
        .or_else(|| props["RunArguments"].as_str())
        .unwrap_or("");
    let args = shell_words::split(args).map_err(io::Error::other)?;
    Ok(
        json!({"program":assembly,"cwd":cwd,"args":args,"env":vars,"stopAtEntry":false,"justMyCode":true}),
    )
}

fn read_packet(input: &mut impl BufRead) -> io::Result<Value> {
    let mut size = None;
    loop {
        let mut line = String::new();
        if input.read_line(&mut line)? == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        if line.trim().is_empty() {
            break;
        }
        if let Some(n) = line.strip_prefix("Content-Length:") {
            size = n.trim().parse::<usize>().ok();
        }
    }
    let mut bytes = vec![
        0;
        size.filter(|n| *n <= 16 * 1024 * 1024)
            .ok_or_else(|| io::Error::other("Longitud DAP inválida"))?
    ];
    input.read_exact(&mut bytes)?;
    serde_json_lenient::from_slice(&bytes).map_err(io::Error::other)
}

struct Client {
    input: ChildStdin,
    seq: u64,
    points: Points,
}
impl Client {
    fn send(&mut self, command: &str, args: Value) -> io::Result<()> {
        self.seq += 1;
        let data =
            json!({"seq":self.seq,"type":"request","command":command,"arguments":args}).to_string();
        write!(self.input, "Content-Length: {}\r\n\r\n{}", data.len(), data)?;
        self.input.flush()
    }
    fn set(&mut self, points: Points) -> io::Result<()> {
        let mut all = points.clone();
        for key in self.points.keys() {
            all.entry(key.clone()).or_default();
        }
        for (file, lines) in all {
            let bp: Vec<_> = lines.iter().map(|line| json!({"line":line})).collect();
            self.send(
                "setBreakpoints",
                json!({"source":{"path":file},"breakpoints":bp}),
            )?;
        }
        self.points = points;
        Ok(())
    }
}

fn session(
    client: &mut Client,
    rx: mpsc::Receiver<Value>,
    start: Value,
    attach: bool,
    out: &Shared,
    stop: &AtomicBool,
) -> io::Result<()> {
    client.send("initialize",json!({"adapterID":"coreclr","linesStartAt1":true,"columnsStartAt1":true,"pathFormat":"path","supportsRunInTerminalRequest":false}))?;
    let mut thread_id = None;
    let mut started = false;
    let mut locals_ref = None;
    let mut trace_ref = None;
    let mut scopes_ref = None;
    while !stop.load(Ordering::Relaxed) {
        if started {
            let controls = std::mem::take(&mut out.lock().unwrap().debug.commands);
            for control in controls {
                match control {
                    Control::Breakpoints(points) => client.set(points)?,
                    Control::Resume(cmd) => {
                        if let Some(id) = thread_id.take() {
                            client.send(cmd, json!({"threadId":id}))?;
                            let mut log = out.lock().unwrap();
                            log.debug.cursor = Some(Cursor::Clear);
                            log.debug.paused = false;
                            log.phase("Depurando");
                        }
                    }
                }
            }
        }
        let msg = match rx.recv_timeout(Duration::from_millis(40)) {
            Ok(m) => m,
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(_) => return Err(io::Error::other("NetCoreDbg cerró la conexión")),
        };
        let body = &msg["body"];
        let seq = msg["request_seq"].as_u64();
        if msg["success"] == false {
            let reason = msg["message"].as_str().unwrap_or("Solicitud rechazada");
            if matches!(
                msg["command"].as_str(),
                Some("initialize" | "launch" | "attach" | "configurationDone")
            ) {
                return Err(io::Error::other(reason.to_owned()));
            }
            out.lock().unwrap().note(format!("DAP · {reason}"));
            continue;
        }
        let name = msg["event"]
            .as_str()
            .or_else(|| msg["command"].as_str())
            .unwrap_or_default();
        match name {
            "initialize" => {
                client.send(if attach { "attach" } else { "launch" }, start.clone())?;
                let mut initial = Points::new();
                for c in std::mem::take(&mut out.lock().unwrap().debug.commands) {
                    if let Control::Breakpoints(p) = c {
                        initial = p;
                    }
                }
                client.set(initial)?;
                client.send("configurationDone", json!({}))?;
                started = true;
                out.lock().unwrap().phase("Depurando");
            }
            "output" => {
                if let Some(text) = body["output"].as_str()
                    && body["category"] != "telemetry"
                {
                    for line in text.lines() {
                        out.lock().unwrap().note(
                            line.chars()
                                .filter(|c| !c.is_control())
                                .take(8192)
                                .collect(),
                        );
                    }
                }
            }
            "stopped" => {
                let id = body["threadId"]
                    .as_u64()
                    .ok_or_else(|| io::Error::other("Pausa sin hilo DAP"))?;
                thread_id = Some(id);
                scopes_ref = None;
                locals_ref = None;
                client.send("stackTrace", json!({"threadId":id,"levels":12}))?;
                trace_ref = Some(client.seq);
                let mut log = out.lock().unwrap();
                log.debug.stack.clear();
                log.debug.locals.clear();
                log.debug.paused = true;
                log.phase("En pausa");
            }
            "stackTrace" if thread_id.is_some() && seq == trace_ref => {
                if let Some(frames) = body["stackFrames"].as_array()
                    && let Some(first) = frames.first()
                {
                    client.send("scopes", json!({"frameId":first["id"]}))?;
                    scopes_ref = Some(client.seq);
                    let mut log = out.lock().unwrap();
                    log.debug.stack = frames
                        .iter()
                        .map(|f| format!("{} · {}", f["name"].as_str().unwrap_or("?"), f["line"]))
                        .collect();
                    if let (Some(path), Some(line)) =
                        (first["source"]["path"].as_str(), first["line"].as_u64())
                    {
                        log.debug.cursor = Some(Cursor::At(path.into(), line));
                    }
                    log.changed = true;
                }
            }
            "scopes" if thread_id.is_some() && seq == scopes_ref => {
                if let Some(scope) = body["scopes"]
                    .as_array()
                    .and_then(|items| items.iter().find(|s| s["expensive"] != true))
                {
                    client.send(
                        "variables",
                        json!({"variablesReference":scope["variablesReference"],"count":50}),
                    )?;
                    locals_ref = Some(client.seq);
                }
            }
            "variables" if thread_id.is_some() && seq == locals_ref => {
                if let Some(items) = body["variables"].as_array() {
                    let mut log = out.lock().unwrap();
                    log.debug.locals = items
                        .iter()
                        .take(50)
                        .map(|v| {
                            format!(
                                "{} = {}",
                                v["name"].as_str().unwrap_or("?"),
                                v["value"].as_str().unwrap_or("?")
                            )
                        })
                        .collect();
                    log.changed = true;
                }
            }
            "exited" | "terminated" => return Ok(()),
            _ => {}
        }
    }
    Ok(())
}

pub fn run(task: &Task, out: &Shared, stop: &AtomicBool) -> io::Result<ExitStatus> {
    out.lock().unwrap().phase("Iniciando depurador");
    let attach = matches!(task.action, Action::Attach(_));
    let start = if let Action::Attach(pid) = task.action {
        json!({"processId":pid})
    } else {
        launch(task)?
    };
    if stop.load(Ordering::Relaxed) {
        return Err(io::ErrorKind::Interrupted.into());
    }
    let mut child = Command::new(adapter())
        .arg("--interpreter=vscode")
        .process_group(0)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| io::Error::other(format!("NetCoreDbg · {e} · revisa VISUALVIM_NETCOREDBG")))?;
    let mut client = Client {
        input: child.stdin.take().unwrap(),
        seq: 0,
        points: Points::new(),
    };
    let mut input = BufReader::new(child.stdout.take().unwrap());
    let (tx, rx) = mpsc::sync_channel(128);
    thread::spawn(move || {
        while let Ok(packet) = read_packet(&mut input) {
            if tx.send(packet).is_err() {
                break;
            }
        }
    });
    let result = session(&mut client, rx, start, attach, out, stop);
    let _ = client.send("disconnect", json!({"terminateDebuggee":!attach}));
    let end = Instant::now() + Duration::from_secs(3);
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if Instant::now() >= end {
            let _ = killpg(Pid::from_raw(child.id() as i32), Signal::SIGKILL);
            break child.wait()?;
        }
        thread::sleep(Duration::from_millis(30));
    };
    result.map(|_| status)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dap_frames_use_utf8_byte_counts_and_keep_packet_boundaries() {
        let payload = r#"{"type":"event","body":{"output":"área"}}"#;
        let frame = format!("Content-Length: {}\r\n\r\n{payload}", payload.len());
        let mut stream = io::Cursor::new(frame.repeat(2));
        for _ in 0..2 {
            assert_eq!(read_packet(&mut stream).unwrap()["body"]["output"], "área");
        }
        assert!(read_packet(&mut stream).is_err());
    }

    #[test]
    fn reject_invalid_dap_frames() {
        for frame in [
            "Missing: 4\r\n\r\nnull",
            "Content-Length: 999999999\r\n\r\n",
            "Content-Length: 10\r\n\r\n{}",
        ] {
            assert!(read_packet(&mut frame.as_bytes()).is_err());
        }
    }
}
