//! A separate, configuration-free Neovim owns the shell PTY and emulates ANSI.
use crate::{
    core::platform::{Group, tools},
    event::Message,
};
use rmpv::Value;
use std::{
    io::{self, BufReader, Write},
    path::Path,
    process::{Child, Command, Stdio},
    sync::mpsc::SyncSender,
    thread,
    time::Duration,
};

const START: &str = r#"
local commands = ...
vim.o.laststatus = 0
vim.o.showmode = false
vim.o.showcmd = false
vim.o.ruler = false
vim.o.cmdheight = 0
vim.o.mouse = 'a'
vim.o.termguicolors = true
vim.o.number = false
vim.o.signcolumn = 'no'
vim.o.fillchars = 'eob: '
local channel = vim.api.nvim_list_uis()[1].chan
for _, candidate in ipairs(commands) do
  local ok, job = pcall(vim.fn.jobstart, candidate[2], {
    term = true,
    on_exit = function(_, code) vim.rpcnotify(channel, 'vv_exit', code) end,
  })
  if ok and job > 0 then
    vim.bo.scrollback = 5000
    -- Keep Ctrl-\\ Ctrl-N inside the shell instead of entering host Normal mode.
    vim.keymap.set('t', '<C-\\>', function() vim.fn.chansend(job, string.char(28)) end)
    vim.cmd.startinsert()
    vim.rpcnotify(channel, 'vv_ready', candidate[1])
    return
  end
end
vim.rpcnotify(channel, 'vv_failed')
"#;

#[cfg(windows)]
fn commands() -> Vec<Value> {
    // Neovim may reject WindowsApps execution aliases even if PATH finds them.
    [
        ("pwsh", "PowerShell (pwsh)"),
        ("powershell", "Windows PowerShell"),
    ]
    .into_iter()
    .filter_map(|(name, title)| {
        let path = tools::resolve(name).ok()?;
        Some(Value::Array(vec![
            title.into(),
            Value::Array(vec![
                path.to_string_lossy().as_ref().into(),
                "-NoLogo".into(),
                "-NoProfile".into(),
            ]),
        ]))
    })
    .collect()
}

#[cfg(unix)]
fn commands() -> Vec<Value> {
    let mut paths = vec![std::path::PathBuf::from("/bin/sh")];
    if let Some(path) = std::env::var_os("SHELL").map(std::path::PathBuf::from)
        && path.is_absolute()
        && path != paths[0]
        && path.is_file()
    {
        paths.insert(0, path);
    }
    paths
        .iter()
        .map(|path| {
            Value::Array(vec![
                crate::core::workspace::name(path).into(),
                Value::Array(vec![path.to_string_lossy().as_ref().into()]),
            ])
        })
        .collect()
}

pub enum Program {
    Shell,
    Lazygit,
}

pub type Colors = [Option<String>; 2];

pub struct Host {
    child: Child,
    group: Group,
    pub size: (u16, u16),
    pub title: String,
}

impl Host {
    pub fn send(&mut self, method: &str, args: Vec<Value>) -> io::Result<()> {
        let msg = Value::Array(vec![2.into(), method.into(), Value::Array(args)]);
        let mut bytes = vec![];
        rmpv::encode::write_value(&mut bytes, &msg).map_err(io::Error::other)?;
        self.child.stdin.as_mut().unwrap().write_all(&bytes)
    }

    pub fn colors(&mut self, colors: Colors) -> io::Result<()> {
        let attrs = ["fg", "bg"]
            .into_iter()
            .zip(&colors)
            .filter_map(|(name, color)| Some((name.into(), color.as_deref()?.into())))
            .collect();
        self.send(
            "nvim_set_hl",
            vec![0.into(), "Normal".into(), Value::Map(attrs)],
        )
    }

    pub fn resize(&mut self, size: (u16, u16)) -> io::Result<()> {
        if self.size != size {
            self.size = size;
            self.send("nvim_ui_try_resize", vec![size.0.into(), size.1.into()])?;
        }
        Ok(())
    }

    pub fn start(
        root: &Path,
        tx: SyncSender<Message>,
        id: u64,
        size: (u16, u16),
        program: Program,
        colors: Colors,
    ) -> io::Result<Self> {
        let (argv, message): (Vec<Value>, fn(u64, Value) -> Message) = match program {
            Program::Shell => (commands(), Message::Shell),
            Program::Lazygit => {
                let path = tools::resolve("lazygit")?;
                let command = Value::Array(vec![path.to_string_lossy().as_ref().into()]);
                (
                    vec![Value::Array(vec!["Lazygit".into(), command])],
                    Message::Lazygit,
                )
            }
        };
        let mut cmd = Command::new(tools::resolve("nvim")?);
        cmd.args(["--embed", "-u", "NONE", "-i", "NONE", "-n", "--noplugin"])
            .env("NVIM_APPNAME", crate::config::APP_NAME)
            .current_dir(root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let (mut child, group) = Group::spawn(&mut cmd)?;
        let mut reader = BufReader::new(child.stdout.take().unwrap());
        thread::spawn(move || {
            while let Ok(msg) = rmpv::decode::read_value(&mut reader) {
                if tx.send(message(id, msg)).is_err() {
                    return;
                }
            }
            let _ = tx.send(message(id, Value::Nil));
        });
        let mut host = Self {
            child,
            group,
            size,
            title: String::new(),
        };
        host.send(
            "nvim_ui_attach",
            vec![
                size.0.into(),
                size.1.into(),
                Value::Map(vec![
                    ("rgb".into(), true.into()),
                    ("ext_linegrid".into(), true.into()),
                ]),
            ],
        )?;
        host.colors(colors)?;
        host.send(
            "nvim_exec_lua",
            vec![START.into(), Value::Array(vec![Value::Array(argv)])],
        )?;
        Ok(host)
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        let _ = self.send("nvim_command", vec!["qa!".into()]);
        self.child.stdin.take();
        for _ in 0..30 {
            if let Ok(Some(_)) = self.child.try_wait() {
                return;
            }
            thread::sleep(Duration::from_millis(10));
        }
        let _ = self.group.kill();
        let _ = self.child.wait();
    }
}
