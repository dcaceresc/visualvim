use crate::i18n::tr;
// Minimal DAP client. The adapter owns launch and attach. Neovim never spawns a debuggee.
mod breakpoints;
use crate::core::dotnet::runner::{Action, Shared, Task};
use crate::core::platform::Group;
use serde_json_lenient::{Value, from_str_lenient, json};
use std::{
    collections::{BTreeMap, VecDeque},
    fs,
    io::{self, BufRead, BufReader, Write},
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
    Frame(i64),
    Resume(&'static str),
}
pub enum Cursor {
    At(String, u64),
    Inspect(String, u64),
    Clear,
    Restore,
}
pub struct StackFrame {
    pub id: i64,
    pub name: String,
    pub source: Option<(String, u64)>,
}
fn field(value: &Value) -> String {
    value
        .as_str()
        .unwrap_or("?")
        .chars()
        .filter(|c| !c.is_control())
        .take(4096)
        .collect()
}
impl StackFrame {
    fn parse(frame: &Value) -> Option<Self> {
        let source = frame["source"]["path"]
            .as_str()
            .zip(frame["line"].as_u64())
            .filter(|(file, line)| *line > 0 && std::path::Path::new(file).is_file())
            .map(|(file, line)| (file.into(), line));
        Some(Self {
            id: frame["id"].as_i64()?,
            name: field(&frame["name"]),
            source,
        })
    }
}
pub struct Local {
    pub name: String,
    pub value: String,
    pub kind: String,
}
#[derive(Default)]
pub struct View {
    pub cursor: Option<Cursor>,
    pub paused: bool,
    pub reason: String,
    pub line: Option<u64>,
    pub stack: Vec<StackFrame>,
    pub inspected: Option<i64>,
    pub locals: Vec<Local>,
    pub verified: Option<Points>,
    pub commands: VecDeque<Control>,
}

fn launch(task: &Task) -> io::Result<Value> {
    let dir = task.target.parent().unwrap();
    let result = Command::new(crate::core::platform::tools::resolve("dotnet")?)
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
        .map_err(|_| io::Error::other(tr("No se pudo consultar TargetPath en MSBuild")))?;
    let props = &doc["Properties"];
    let file = props["TargetPath"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| io::Error::other(tr("Falta TargetPath")))?;
    let assembly = crate::core::workspace::project_path(dir, file);
    if !result.status.success() || !assembly.is_file() {
        return Err(io::Error::other(tr(
            "Ensamblado no encontrado para la configuración elegida",
        )));
    }
    let mut profile = Value::Null;
    if let Some(name) = &task.profile {
        let raw = fs::read_to_string(dir.join("Properties/launchSettings.json"))?;
        let mut data: Value =
            from_str_lenient(raw.trim_start_matches('\u{feff}')).map_err(io::Error::other)?;
        profile = data["profiles"][name].take();
        if profile["commandName"] != "Project" {
            return Err(io::Error::other(tr("Perfil de lanzamiento no válido")));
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
    let cwd = crate::core::workspace::project_path(
        dir,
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
            .ok_or_else(|| io::Error::other(tr("Longitud DAP inválida")))?
    ];
    input.read_exact(&mut bytes)?;
    // NetCoreDbg can embed console bytes in a Windows code page in output
    // events. Consume the exact byte count first and keep protocol data strict.
    let text = String::from_utf8_lossy(&bytes);
    let packet: Value = serde_json_lenient::from_str(&text).map_err(io::Error::other)?;
    if matches!(text, std::borrow::Cow::Owned(_)) && packet["event"] != "output" {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            tr("UTF-8 inválido en DAP"),
        ));
    }
    Ok(packet)
}

struct Client {
    input: ChildStdin,
    seq: u64,
    points: Points,
    bindings: breakpoints::Bindings,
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
            #[cfg(windows)]
            let path = file.replace('/', "\\");
            #[cfg(not(windows))]
            let path = &file;
            let bp: Vec<_> = lines.iter().map(|line| json!({"line":line})).collect();
            self.send(
                "setBreakpoints",
                json!({"source":{"path":path},"breakpoints":bp}),
            )?;
            self.bindings.request(self.seq, file, lines);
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
    client.send("initialize",json!({"adapterID":"coreclr","linesStartAt1":true,"columnsStartAt1":true,"pathFormat":"path","supportsRunInTerminalRequest":false,"supportsVariableType":true}))?;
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
                    Control::Frame(id) => {
                        if thread_id.is_none() {
                            continue;
                        }
                        let mut log = out.lock().unwrap();
                        let Some((path, line)) = log
                            .debug
                            .stack
                            .iter()
                            .find(|f| f.id == id)
                            .and_then(|f| f.source.clone())
                        else {
                            continue;
                        };
                        log.debug.cursor = Some(Cursor::Inspect(path, line));
                        log.debug.inspected = Some(id);
                        log.debug.locals.clear();
                        log.changed = true;
                        drop(log);
                        locals_ref = None;
                        client.send("scopes", json!({"frameId":id}))?;
                        scopes_ref = Some(client.seq);
                    }
                    Control::Resume(cmd) => {
                        if let Some(id) = thread_id.take() {
                            client.send(cmd, json!({"threadId":id}))?;
                            let mut log = out.lock().unwrap();
                            log.debug.cursor = Some(Cursor::Clear);
                            log.debug.paused = false;
                            log.phase(tr("Depurando"));
                        }
                    }
                }
            }
        }
        let msg = match rx.recv_timeout(Duration::from_millis(40)) {
            Ok(m) => m,
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(_) => return Err(io::Error::other(tr("NetCoreDbg cerró la conexión"))),
        };
        let body = &msg["body"];
        let seq = msg["request_seq"].as_u64();
        if let Some(verified) = client.bindings.update(&msg) {
            let mut log = out.lock().unwrap();
            log.debug.verified = Some(verified);
            log.changed = true;
        }
        if msg["success"] == false {
            let reason = msg["message"].as_str().unwrap_or(tr("Solicitud rechazada"));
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
                out.lock().unwrap().phase(tr("Depurando"));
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
                    .ok_or_else(|| io::Error::other(tr("Pausa sin hilo DAP")))?;
                thread_id = Some(id);
                scopes_ref = None;
                locals_ref = None;
                client.send("stackTrace", json!({"threadId":id,"levels":12}))?;
                trace_ref = Some(client.seq);
                let mut log = out.lock().unwrap();
                log.debug.stack.clear();
                log.debug.inspected = None;
                log.debug.cursor = Some(Cursor::Clear);
                log.debug.locals.clear();
                log.debug.paused = true;
                log.debug.line = None;
                log.debug.reason = match body["reason"].as_str() {
                    Some("breakpoint") => "breakpoint",
                    Some("step") => tr("paso"),
                    Some("exception") => tr("excepción"),
                    Some("entry") => tr("inicio"),
                    _ => "",
                }
                .into();
                log.phase(tr("En pausa"));
            }
            "stackTrace" if thread_id.is_some() && seq == trace_ref => {
                if let Some(frames) = body["stackFrames"].as_array()
                    && let Some(first) = frames.first()
                {
                    client.send("scopes", json!({"frameId":first["id"]}))?;
                    scopes_ref = Some(client.seq);
                    let mut log = out.lock().unwrap();
                    log.debug.stack = frames.iter().filter_map(StackFrame::parse).collect();
                    log.debug.inspected = first["id"].as_i64();
                    if let Some((path, line)) =
                        log.debug.stack.first().and_then(|f| f.source.clone())
                    {
                        log.debug.line = Some(line);
                        log.debug.cursor = Some(Cursor::At(path, line));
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
                        .map(|v| Local {
                            name: field(&v["name"]),
                            value: field(&v["value"]),
                            kind: v["type"]
                                .as_str()
                                .map(|_| field(&v["type"]))
                                .unwrap_or_default(),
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
    {
        let mut log = out.lock().unwrap();
        log.building = false;
        log.phase(tr("Iniciando depurador"));
    }
    let attach = matches!(task.action, Action::Attach(_));
    let start = if let Action::Attach(pid) = task.action {
        json!({"processId":pid})
    } else {
        launch(task)?
    };
    if stop.load(Ordering::Relaxed) {
        return Err(io::ErrorKind::Interrupted.into());
    }
    let (mut child, group) = Group::spawn(
        Command::new(crate::core::platform::tools::resolve("netcoredbg")?)
            .arg("--interpreter=vscode")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null()),
    )
    .map_err(|e| {
        io::Error::other(tr_format!(
            "NetCoreDbg · {e} · revisa VISUALVIM_NETCOREDBG",
            "NetCoreDbg · {e} · check VISUALVIM_NETCOREDBG"
        ))
    })?;
    let mut client = Client {
        input: child.stdin.take().unwrap(),
        seq: 0,
        points: Points::new(),
        bindings: Default::default(),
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
            group.kill()?;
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
    fn non_utf8_console_output_does_not_disconnect_the_debugger() {
        let mut stream = Vec::new();
        for packet in [
            &b"{\"event\":\"output\",\"body\":{\"output\":\"\xe1\"}}"[..],
            br#"{"event":"stopped"}"#,
            b"{\"event\":\"stopped\",\"path\":\"\xe1\"}",
        ] {
            write!(&mut stream, "Content-Length: {}\r\n\r\n", packet.len()).unwrap();
            stream.extend_from_slice(packet);
        }
        let mut stream = stream.as_slice();
        assert_eq!(read_packet(&mut stream).unwrap()["event"], "output");
        assert_eq!(read_packet(&mut stream).unwrap()["event"], "stopped");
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
