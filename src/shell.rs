//! A separate, configuration-free Neovim owns the shell PTY and emulates ANSI.
mod lazygit;
use crate::{event::Message, event::input, grid::Grid, platform::Group, tools, ui};
use crossterm::event::{Event, KeyCode, KeyEventKind, MouseEventKind};
pub use lazygit::Lazygit;
use ratatui::{
    Frame,
    layout::Rect,
    widgets::{Block, Paragraph},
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
                crate::workspace::name(path).into(),
                Value::Array(vec![path.to_string_lossy().as_ref().into()]),
            ])
        })
        .collect()
}

struct Host {
    child: Child,
    group: Group,
    size: (u16, u16),
    theme: &'static crate::theme::Theme,
    title: String,
}

impl Host {
    fn send(&mut self, method: &str, args: Vec<Value>) -> io::Result<()> {
        let msg = Value::Array(vec![2.into(), method.into(), Value::Array(args)]);
        let mut bytes = vec![];
        rmpv::encode::write_value(&mut bytes, &msg).map_err(io::Error::other)?;
        self.child.stdin.as_mut().unwrap().write_all(&bytes)
    }

    fn colors(&mut self) -> io::Result<()> {
        self.theme = ui::theme();
        let normal = self.theme.panel;
        let mut attrs = vec![];
        for (name, color) in [("fg", normal.fg), ("bg", normal.bg)] {
            if let Some(c) = color {
                attrs.push((name.into(), c.to_string().into()));
            }
        }
        self.send(
            "nvim_set_hl",
            vec![0.into(), "Normal".into(), Value::Map(attrs)],
        )
    }

    fn resize(&mut self, size: (u16, u16)) -> io::Result<()> {
        if self.size != size {
            self.size = size;
            self.send("nvim_ui_try_resize", vec![size.0.into(), size.1.into()])?;
        }
        Ok(())
    }

    fn start(
        root: &Path,
        tx: SyncSender<Message>,
        id: u64,
        size: (u16, u16),
        argv: Vec<Value>,
        message: fn(u64, Value) -> Message,
    ) -> io::Result<Self> {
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
            theme: ui::theme(),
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
        host.colors()?;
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

#[derive(Default)]
pub struct Shell {
    host: Option<Host>,
    grid: Grid,
    id: u64,
    status: String,
    pub focused: bool,
    pub area: Rect,
}

impl Shell {
    fn stopped(&mut self, message: String) {
        self.host = None;
        self.focused = false;
        self.status = message;
        self.grid = Grid::default();
    }

    pub fn update(&mut self, id: u64, msg: Value) -> bool {
        if self.host.is_none() || id != self.id {
            return false;
        }
        match msg[1].as_str() {
            Some("redraw") => return self.grid.update(&msg[2]),
            Some("vv_ready") => {
                self.host.as_mut().unwrap().title = msg[2][0].as_str().unwrap_or_default().into();
            }
            Some("vv_failed") => {
                self.stopped("No se pudo iniciar el intérprete · Alt+J reintentar".into())
            }
            Some("vv_exit") => {
                self.stopped(format!("Sesión cerrada ({}) · Alt+J reiniciar", msg[2][0]))
            }
            Some("nvim_error_event") => {
                self.stopped(msg[2][1].as_str().unwrap_or("Error de terminal").into())
            }
            _ if msg.is_nil() => self.stopped("Terminal desconectada · Alt+J reiniciar".into()),
            _ => return false,
        }
        true
    }

    // Hidden panels retain their PTY and its last useful dimensions.
    pub fn sync(&mut self, root: &Path, tx: &SyncSender<Message>) {
        if self.area.width < 12 || self.area.height < 3 {
            self.focused = false;
            return;
        }
        let size = (self.area.width, self.area.height - 1);
        let result = if let Some(host) = &mut self.host {
            if host.size != size {
                host.resize(size)
            } else if !std::ptr::eq(host.theme, ui::theme()) {
                host.colors()
            } else {
                Ok(())
            }
        } else if self.focused {
            self.id += 1;
            Host::start(root, tx.clone(), self.id, size, commands(), Message::Shell)
                .map(|host| self.host = Some(host))
        } else {
            Ok(())
        };
        if let Err(e) = result {
            self.stopped(format!("Terminal: {e}"));
        }
    }

    pub fn input(&mut self, event: &Event) -> bool {
        if !self.focused && !matches!(event, Event::Mouse(_)) {
            return false;
        }
        let mut event = event.clone();
        match &mut event {
            Event::Mouse(m) => {
                if !self.area.contains((m.column, m.row).into()) {
                    if matches!(m.kind, MouseEventKind::Down(_)) {
                        self.focused = false;
                    }
                    return false;
                }
                if matches!(
                    m.kind,
                    MouseEventKind::Down(crossterm::event::MouseButton::Left)
                ) {
                    self.focused = true;
                }
                if !matches!(
                    m.kind,
                    MouseEventKind::ScrollUp | MouseEventKind::ScrollDown
                ) || m.row == self.area.y
                {
                    return true;
                }
                m.row -= self.area.y + 1;
                m.column -= self.area.x;
            }
            Event::Key(k) if k.code == KeyCode::Esc && k.kind != KeyEventKind::Release => {
                self.focused = false;
                return true;
            }
            Event::Key(k) if k.kind == KeyEventKind::Release => return true,
            Event::Key(k) if matches!(k.code, KeyCode::F(_)) => {
                self.focused = false;
                return false;
            }
            Event::Key(_) | Event::Paste(_) => {}
            _ => return false,
        }
        if let Some(host) = &mut self.host
            && let Some((method, args)) = input::translate(event)
            && let Err(e) = host.send(method, args)
        {
            self.stopped(format!("Terminal: {e}"));
        }
        true
    }

    pub fn render(&mut self, f: &mut Frame, area: Rect, focused: bool) {
        self.area = area;
        if area.is_empty() {
            return;
        }
        f.render_widget(Block::default().style(ui::theme().panel), area);
        let hint = if focused { "Esc volver" } else { "Alt+J" };
        let title = self
            .host
            .as_ref()
            .filter(|h| !h.title.is_empty())
            .map_or_else(|| "Terminal".into(), |h| format!("Terminal · {}", h.title));
        let width = if area.width >= 28 {
            area.width - 3
        } else {
            area.width
        };
        let caption = if width >= 36 {
            format!(
                "{}   {hint}",
                ui::middle(&title, width as usize - hint.len() - 5)
            )
        } else {
            ui::middle(&title, width.saturating_sub(2) as usize)
        };
        ui::header(
            f,
            Rect::new(area.x, area.y, width, 1),
            '›',
            &caption,
            focused,
        );
        let body = Rect::new(area.x, area.y + 1, area.width, area.height - 1);
        if self.host.is_none() {
            let label = if self.status.is_empty() {
                "Clic o Alt+J para iniciar"
            } else {
                &self.status
            };
            f.render_widget(
                Paragraph::new(format!("  {label}")).style(ui::theme().secondary),
                body,
            );
        } else {
            f.render_widget(&self.grid, body);
            if focused && self.grid.cursor.0 < body.width && self.grid.cursor.1 < body.height {
                f.set_cursor_position((body.x + self.grid.cursor.0, body.y + self.grid.cursor.1));
            }
        }
    }
}
