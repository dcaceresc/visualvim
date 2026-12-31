//! Process and MessagePack transport for one embedded editor.
pub mod redraw;
pub mod resources;
use crate::{
    config,
    core::platform::tools,
    core::workspace::Workspace,
    event::{Message, Sender},
};
use rmpv::Value;
use std::{
    io::{self, BufReader},
    process::{Child, ChildStdin, Command, Stdio},
    thread,
};

pub struct Nvim {
    child: Child,
    writer: ChildStdin,
    // Keep standalone resources alive until the editor has exited.
    _runtime: resources::Runtime,
}

impl Nvim {
    pub fn start(
        tx: Sender,
        colors: String,
        ws: &Workspace,
        prefs: &serde_json_lenient::Value,
    ) -> io::Result<Self> {
        let mut cmd = Command::new(tools::resolve("nvim")?);
        if let Ok(server) = tools::resolve("roslyn-language-server") {
            cmd.env("VISUALVIM_ROSLYN", server);
        } else {
            cmd.env_remove("VISUALVIM_ROSLYN");
        }
        let runtime = resources::Runtime::prepare()?;
        cmd.args(["--embed", "--clean", "-i", "NONE", "-u"])
            .arg(runtime.init())
            .env("NVIM_APPNAME", config::APP_NAME)
            .env("VISUALVIM_UI", "1")
            .env("VISUALVIM_OPTIONS", prefs.to_string())
            .env("VISUALVIM_COLORS", colors)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped());
        cmd.current_dir(&ws.root);
        if let Some(path) = &ws.file {
            cmd.arg("--").arg(path);
        }

        let mut child = cmd.spawn()?;
        let writer = child.stdin.take().unwrap();
        let mut reader = BufReader::new(child.stdout.take().unwrap());
        thread::spawn(move || {
            loop {
                match rmpv::decode::read_value(&mut reader) {
                    Ok(msg) => {
                        if tx.send(Message::Rpc(msg)).is_err() {
                            break;
                        }
                    }
                    Err(e) => {
                        let _ = tx.send(Message::End(e.to_string()));
                        break;
                    }
                }
            }
        });

        Ok(Self {
            child,
            writer,
            _runtime: runtime,
        })
    }

    pub fn send(&mut self, id: Option<u64>, method: &str, params: Vec<Value>) -> io::Result<()> {
        let msg = match id {
            Some(id) => Value::Array(vec![
                0.into(),
                id.into(),
                method.into(),
                Value::Array(params),
            ]),
            None => Value::Array(vec![2.into(), method.into(), Value::Array(params)]),
        };
        rmpv::encode::write_value(&mut self.writer, &msg).map_err(io::Error::other)
    }

    pub fn lua(&mut self, id: Option<u64>, code: &str, args: Vec<Value>) -> io::Result<()> {
        self.send(id, "nvim_exec_lua", vec![code.into(), Value::Array(args)])
    }

    pub fn attach(&mut self, width: u16, height: u16) -> io::Result<()> {
        let attach_options = Value::Map(vec![
            ("rgb".into(), true.into()),
            ("ext_linegrid".into(), true.into()),
        ]);
        self.send(
            None,
            "nvim_ui_attach",
            vec![width.max(1).into(), height.max(1).into(), attach_options],
        )
    }

    pub fn finish(&mut self, reason: String) -> io::Result<()> {
        if self.child.wait()?.success() {
            Ok(())
        } else {
            Err(io::Error::other(tr_format!(
                "Neovim terminó con error: {reason}",
                "Neovim exited with an error: {reason}"
            )))
        }
    }
}

impl Drop for Nvim {
    fn drop(&mut self) {
        if !matches!(self.child.try_wait(), Ok(Some(_))) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}
