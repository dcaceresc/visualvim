use crate::{
    dap::{Control, Cursor, Points},
    runner::{Action, Location, Runner, Task},
    selector::Selector,
};
use crossterm::event::{
    Event, KeyCode as Key, KeyEventKind, KeyModifiers as Mods, MouseButton, MouseEventKind as Mouse,
};
use ratatui::{
    Frame,
    layout::Rect,
    style::Stylize,
    widgets::{Block, Clear, Paragraph},
};
use rmpv::Value;

const ITEMS: [&str; 14] = [
    "b  Compilar",
    "r  Ejecutar",
    "w  Hot Reload",
    "i  Reiniciar",
    "x  Detener",
    "o  Mostrar u ocultar salida",
    "e  Error siguiente",
    "d  Depurar o continuar   F5",
    "p  Breakpoint            F9",
    "n  Avanzar               F10",
    "l  Entrar                F11",
    "u  Salir de llamada      Shift+F11",
    "a  Adjuntar a PID",
    "v  Ver salida o variables",
];
const CHECK: &str = "return {#vim.fn.getbufinfo({bufmodified=1}),VisualVimBreakpoints(false)}";
const SAVE: &str =
    "vim.cmd('wall'); return {#vim.fn.getbufinfo({bufmodified=1}),VisualVimBreakpoints(false)}";
const OPEN: &str = r#"
local file, line, col = ...
local buf = vim.fn.bufadd(file)
vim.fn.bufload(buf)
vim.api.nvim_win_set_buf(0,buf)
local text = vim.api.nvim_buf_get_lines(buf,line-1,line,false)[1] or ''
local byte = vim.str_byteindex(text, 'utf-16', col-1, false)
vim.api.nvim_win_set_cursor(0,{line,byte})
vim.cmd('normal! zz')
"#;

const PREPARE: u64 = 1;
const NAVIGATE: u64 = 2;
const POINTS: u64 = 3;
const TOGGLE: &str = "return VisualVimBreakpoints(true)";

pub enum Effect {
    Editor,
    Draw,
    Lua(u64, &'static str, Vec<Value>),
}

#[derive(Default)]
pub struct Tasks {
    pub runner: Runner,
    visible: bool,
    focus: bool,
    menu: Option<usize>,
    pending: Option<Task>,
    confirm: bool,
    selected: Option<usize>,
    offset: usize,
    panel: Rect,
    popup: Rect,
    status_start: u16,
    pid: Option<String>,
    old_panel: Option<bool>,
    show_logs: bool,
    scroll: usize,
    first: usize,
}

impl Tasks {
    pub fn height(&self, h: u16) -> u16 {
        if self.visible && h >= 5 {
            (h / 3).clamp(3, 14)
        } else {
            0
        }
    }
    pub fn captures(&self) -> bool {
        self.focus || self.pid.is_some() || self.menu.is_some() || self.pending.is_some()
    }
    fn note(&mut self, s: &str) {
        self.visible = true;
        self.selected = None;
        self.runner.output.lock().unwrap().note(s.into());
    }
    pub fn modal(&self) -> bool {
        self.menu.is_some() || self.confirm || self.pending.is_some() || self.pid.is_some()
    }
    pub fn release_focus(&mut self) {
        self.focus = false;
    }
    pub fn invoke(&mut self, index: usize, selector: &Selector) -> Effect {
        self.menu = None;
        self.focus = false;
        let task = match index {
            0 => selector.task(Action::Build),
            1 => selector.task(Action::Run),
            2 => selector.task(Action::Watch),
            3 => self
                .runner
                .last
                .clone()
                .ok_or("No hay una tarea para reiniciar"),
            4 => {
                self.runner.stop();
                return Effect::Draw;
            }
            5 => {
                self.visible = !self.visible;
                return Effect::Draw;
            }
            7 if !self.runner.debugging() => selector.task(Action::Debug),
            7 | 9 | 10 | 11 => {
                let cmd = match index {
                    7 => "continue",
                    9 => "next",
                    10 => "stepIn",
                    _ => "stepOut",
                };
                self.runner.control(Control::Resume(cmd));
                return Effect::Draw;
            }
            8 => return Effect::Lua(POINTS, TOGGLE, vec![]),
            12 => {
                if !self.runner.active() {
                    self.pid = Some(String::new());
                }
                return Effect::Draw;
            }
            13 => {
                self.show_logs = !self.show_logs;
                self.visible = true;
                return Effect::Draw;
            }
            _ => return self.next_error(),
        };
        if index != 3 && self.runner.active() {
            self.note("Ya hay una tarea activa. Detén o reinicia desde F6.");
            return Effect::Draw;
        }
        match task {
            Ok(t) => {
                self.pending = Some(t);
                Effect::Lua(PREPARE, CHECK, vec![])
            }
            Err(e) => {
                self.note(e);
                Effect::Draw
            }
        }
    }
    pub fn update_points(&mut self, items: &Value) {
        let mut points = Points::new();
        for pair in items.as_array().into_iter().flatten() {
            if let (Some(path), Some(line)) = (pair[0].as_str(), pair[1].as_u64()) {
                points.entry(path.to_owned()).or_default().push(line);
            }
        }
        self.runner.points = points.clone();
        self.runner.control(Control::Breakpoints(points));
    }
    pub fn cursor(&mut self) -> Option<Vec<Value>> {
        let action = self.runner.output.lock().unwrap().debug.cursor.take()?;
        Some(match action {
            Cursor::At(file, line) => {
                self.scroll = 0;
                self.show_logs = false;
                self.visible = true;
                vec!["at".into(), file.into(), line.into()]
            }
            Cursor::Clear => vec!["clear".into()],
            Cursor::Restore => {
                if let Some(visible) = self.old_panel.take() {
                    let out = self.runner.output.lock().unwrap();
                    self.visible =
                        visible || out.phase.starts_with("Error") || out.phase.starts_with("Fall");
                }
                self.focus = false;
                vec!["restore".into()]
            }
        })
    }
    pub fn reply(&mut self, msg: &Value) {
        if msg[1].as_u64() == Some(POINTS) {
            if msg[2].is_nil() {
                self.update_points(&msg[3]);
            } else {
                self.note("No se pudo colocar la marca");
            }
            return;
        }
        if msg[1].as_u64() == Some(NAVIGATE) {
            if !msg[2].is_nil() {
                self.note(&format!("No se pudo abrir la ubicación · {}", msg[2]));
            }
            return;
        }
        if !msg[2].is_nil() {
            self.pending = None;
            self.note(&format!("Neovim · {}", msg[2]));
        } else if let Some(task) = self.pending.take() {
            if msg[3][0].as_u64() == Some(0) {
                if matches!(task.action, Action::Debug | Action::Attach(_)) {
                    self.old_panel.get_or_insert(self.visible);
                    self.update_points(&msg[3][1]);
                }
                self.visible = true;
                self.selected = None;
                self.runner.start(task);
            } else {
                self.confirm = true;
                self.pending = Some(task);
            }
        }
    }
    fn jump(&mut self, loc: Location) -> Effect {
        self.focus = false;
        Effect::Lua(
            NAVIGATE,
            OPEN,
            vec![
                loc.file.to_string_lossy().as_ref().into(),
                (loc.line as u64).into(),
                (loc.column.max(1) as u64).into(),
            ],
        )
    }
    fn next_error(&mut self) -> Effect {
        self.visible = true;
        let next = {
            let out = self.runner.output.lock().unwrap();
            let start = self.selected.map_or(0, |i| i + 1);
            (start..out.lines.len())
                .chain(0..start.min(out.lines.len()))
                .find_map(|i| out.lines[i].error.clone().map(|e| (i, e)))
        };
        if let Some((i, loc)) = next {
            self.selected = Some(i);
            self.jump(loc)
        } else {
            self.note("No hay errores navegables");
            Effect::Draw
        }
    }
    pub fn handle(&mut self, event: &Event, selector: &Selector, size: (u16, u16)) -> Effect {
        let (key, mods) = match event {
            Event::Key(k) if k.kind != KeyEventKind::Release => (Some(k.code), k.modifiers),
            _ => (None, Mods::NONE),
        };
        let mouse = if let Event::Mouse(m) = event {
            Some(m)
        } else {
            None
        };
        let click = mouse.filter(|m| m.kind == Mouse::Down(MouseButton::Left));
        if let Some(pid) = self.pid.as_mut() {
            match key {
                Some(Key::Char(c)) if c.is_ascii_digit() && pid.len() < 10 => pid.push(c),
                Some(Key::Backspace) => {
                    pid.pop();
                }
                Some(Key::Esc) => self.pid = None,
                Some(Key::Enter) => {
                    let number = pid.parse::<u32>().ok().filter(|p| *p > 0);
                    self.pid = None;
                    if let Some(number) = number {
                        match selector.task(Action::Attach(number)) {
                            Ok(task) => {
                                self.pending = Some(task);
                                return Effect::Lua(PREPARE, CHECK, vec![]);
                            }
                            Err(e) => self.note(e),
                        }
                    } else {
                        self.note("PID no válido");
                    }
                }
                _ => {}
            }
            return Effect::Draw;
        }
        if self.confirm {
            match key {
                Some(Key::Char('s')) => {
                    self.confirm = false;
                    return Effect::Lua(PREPARE, SAVE, vec![]);
                }
                Some(Key::Esc | Key::Char('n')) => {
                    self.confirm = false;
                    self.pending = None;
                }
                _ => {}
            }
            return Effect::Draw;
        }
        if self.pending.is_some() {
            return Effect::Draw;
        }
        if let Some(mut index) = self.menu {
            if let Some(m) = click {
                if self.popup.contains((m.column, m.row).into()) {
                    return self.invoke(self.first + (m.row - self.popup.y) as usize, selector);
                }
                self.menu = None;
            }
            match key {
                Some(Key::Esc | Key::F(6)) => self.menu = None,
                Some(Key::Down | Key::Up) => {
                    index = (index
                        + if key == Some(Key::Down) {
                            1
                        } else {
                            ITEMS.len() - 1
                        })
                        % ITEMS.len();
                    self.menu = Some(index);
                }
                Some(Key::Enter) => return self.invoke(index, selector),
                Some(Key::Char(c)) => {
                    if let Some(i) = ITEMS.iter().position(|item| item.starts_with(c)) {
                        return self.invoke(i, selector);
                    }
                }
                _ => {}
            }
            return Effect::Draw;
        }
        if click.is_some_and(|m| {
            m.row == size.1.saturating_sub(1)
                && if size.0 < 70 {
                    m.column < 5
                } else {
                    (self.status_start..self.status_start + 9).contains(&m.column)
                }
        }) || key == Some(Key::F(6))
        {
            self.menu = Some(0);
            return Effect::Draw;
        }
        match key {
            Some(Key::F(5)) if mods.contains(Mods::SHIFT) => return self.invoke(4, selector),
            Some(Key::F(5)) if mods.contains(Mods::CONTROL) => return self.invoke(1, selector),
            Some(Key::Char('B' | 'b')) if mods.contains(Mods::CONTROL | Mods::SHIFT) => {
                return self.invoke(0, selector);
            }
            Some(Key::F(5)) => return self.invoke(7, selector),
            Some(Key::F(9)) => return self.invoke(8, selector),
            Some(Key::F(10)) => return self.invoke(9, selector),
            Some(Key::F(11)) => {
                return self.invoke(if mods.contains(Mods::SHIFT) { 11 } else { 10 }, selector);
            }
            Some(Key::F(8)) => return self.next_error(),
            Some(Key::F(4)) => {
                self.visible = true;
                self.focus = !self.focus;
                return Effect::Draw;
            }
            _ => {}
        }
        let inside = mouse.is_some_and(|m| self.panel.contains((m.column, m.row).into()));
        if click.is_some() && !inside {
            self.focus = false;
        }
        if !self.focus && !inside {
            return Effect::Editor;
        }
        if !self.show_logs && self.runner.output.lock().unwrap().debug.paused {
            match (key, mouse.map(|m| m.kind)) {
                (Some(Key::Down), _) | (_, Some(Mouse::ScrollDown)) => {
                    self.scroll = self.scroll.saturating_add(1)
                }
                (Some(Key::Up), _) | (_, Some(Mouse::ScrollUp)) => {
                    self.scroll = self.scroll.saturating_sub(1)
                }
                (Some(Key::Esc), _) => self.focus = false,
                _ => {}
            }
            return Effect::Draw;
        }
        let len = self.runner.output.lock().unwrap().lines.len();
        let last = len.saturating_sub(1);
        let current = self.selected.unwrap_or(last).min(last);
        if inside && let Some(m) = mouse {
            match m.kind {
                Mouse::Down(MouseButton::Left) => {
                    self.focus = true;
                    self.selected =
                        Some((self.offset + usize::from(m.row - self.panel.y)).min(last));
                }
                Mouse::ScrollUp => self.selected = Some(current.saturating_sub(3)),
                Mouse::ScrollDown => self.selected = Some((current + 3).min(last)),
                _ => return Effect::Draw,
            }
        } else {
            match key {
                Some(Key::Esc) => {
                    self.focus = false;
                    return Effect::Draw;
                }
                Some(Key::Up | Key::Char('k')) => self.selected = Some(current.saturating_sub(1)),
                Some(Key::Down | Key::Char('j')) => self.selected = Some((current + 1).min(last)),
                Some(Key::Home) => self.selected = Some(0),
                Some(Key::End) => self.selected = None,
                Some(Key::Enter) => {}
                _ => return Effect::Draw,
            }
        }
        if key == Some(Key::Enter) || click.is_some() {
            let error = self
                .runner
                .output
                .lock()
                .unwrap()
                .lines
                .get(self.selected.unwrap_or(last))
                .and_then(|l| l.error.clone());
            if let Some(loc) = error {
                return self.jump(loc);
            }
        }
        Effect::Draw
    }

    pub fn render(&mut self, frame: &mut Frame, mode: &str) {
        let area = frame.area();
        self.status_start = 15 + mode.len() as u16;
        let h = self.height(area.height);
        self.panel = Rect::default();
        if h > 0 {
            let out = self.runner.output.lock().unwrap();
            let y = area.height - 1 - h;
            let title = format!(
                " Salida · {}   F4 {}   F8 error",
                out.phase,
                if self.focus { "editor" } else { "salida" }
            );
            frame.render_widget(
                title.black().on_light_blue(),
                Rect::new(0, y, area.width, 1),
            );
            self.panel = Rect::new(0, y + 1, area.width, h - 1);
            let count = (h - 1) as usize;
            if out.debug.paused && !self.show_logs {
                let width = area.width / 2;
                self.scroll = self.scroll.min(
                    out.debug
                        .stack
                        .len()
                        .max(out.debug.locals.len())
                        .saturating_sub(count.saturating_sub(1)),
                );
                for (x, title, items) in [
                    (0, "Variables", &out.debug.locals),
                    (width, "Pila de llamadas", &out.debug.stack),
                ] {
                    frame.render_widget(title.cyan(), Rect::new(x, y + 1, width, 1));
                    for (i, line) in items
                        .iter()
                        .skip(self.scroll)
                        .take(count.saturating_sub(1))
                        .enumerate()
                    {
                        frame
                            .render_widget(line.as_str(), Rect::new(x, y + 2 + i as u16, width, 1));
                    }
                }
            } else {
                let last = out.lines.len().saturating_sub(1);
                let selected = self.selected.unwrap_or(last).min(last);
                self.offset = if self.selected.is_none() {
                    out.lines.len().saturating_sub(count)
                } else {
                    self.offset
                        .min(selected)
                        .max((selected + 1).saturating_sub(count))
                        .min(out.lines.len().saturating_sub(count))
                };
                for (i, entry) in out.lines.iter().enumerate().skip(self.offset).take(count) {
                    let line = entry.text.as_str();
                    let label = if i == selected && (self.focus || self.selected.is_some()) {
                        line.black().on_yellow()
                    } else if entry.stderr || entry.error.is_some() {
                        line.light_red()
                    } else {
                        line.white()
                    };
                    frame.render_widget(
                        label,
                        Rect::new(0, y + 1 + (i - self.offset) as u16, area.width, 1),
                    );
                }
            }
        }
        if self.menu.is_some() || self.confirm || self.pid.is_some() {
            let height = area.height.min(if self.menu.is_none() {
                5
            } else {
                ITEMS.len() as u16 + 2
            });
            let width = area.width.min(50);
            let rect = Rect::new(
                (area.width - width) / 2,
                (area.height - height) / 2,
                width,
                height,
            );
            let block = Block::bordered().title(" Tareas .NET ");
            self.popup = block.inner(rect);
            frame.render_widget(Clear, rect);
            frame.render_widget(block, rect);
            if let Some(pid) = &self.pid {
                frame.render_widget(
                    Paragraph::new(format!("PID .NET: {pid}\nEnter adjuntar · Esc cancelar")),
                    self.popup,
                );
            } else if self.confirm {
                let text =
                    "¿Guardar cambios antes de continuar?\ns guardar y continuar · Esc cancelar";
                frame.render_widget(Paragraph::new(text).wrap(Default::default()), self.popup);
            } else {
                self.first = (self.menu.unwrap_or(0) + 1).saturating_sub(self.popup.height.into());
                for (i, label) in ITEMS
                    .iter()
                    .skip(self.first)
                    .take(self.popup.height.into())
                    .enumerate()
                {
                    let line = if Some(i + self.first) == self.menu {
                        label.black().on_cyan()
                    } else {
                        label.white()
                    };
                    frame.render_widget(
                        line,
                        Rect::new(self.popup.x, self.popup.y + i as u16, self.popup.width, 1),
                    );
                }
            }
        }
    }
}
