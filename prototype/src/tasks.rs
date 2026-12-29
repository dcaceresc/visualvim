mod inspection;
use inspection::Inspection;
mod problems;
use crate::{
    dap::{Control, Cursor, Points},
    runner::{Action, Location, Runner, Session, Task},
    selector::Selector,
    ui::{self, Focus},
};
use crossterm::event::{
    Event, KeyCode as Key, KeyEventKind, KeyModifiers as Mods, MouseButton, MouseEventKind as Mouse,
};
use problems::Problems;
use ratatui::{
    Frame,
    layout::Rect,
    text::{Line, Span},
    widgets::{Block, Clear, Paragraph},
};
use rmpv::Value;

fn build_summary(out: &crate::runner::Output) -> Line<'static> {
    let theme = ui::theme();
    let warnings = out.problems.len().saturating_sub(out.errors);
    let errors = if out.errors == 1 { "error" } else { "errores" };
    let notices = if warnings == 1 { "aviso" } else { "avisos" };
    let lines = if out.lines.len() == 1 {
        "línea"
    } else {
        "líneas"
    };
    Line::from(vec![
        Span::styled(
            format!(" × {} {errors} ", out.errors),
            if out.errors == 0 {
                theme.run
            } else {
                theme.error
            },
        ),
        Span::styled(format!(" ! {warnings} {notices} "), theme.warning),
        Span::styled(format!(" · {} {lines}", out.lines.len()), theme.secondary),
    ])
}

const ITEMS: [&str; 15] = [
    "b  Compilar",
    "r  Ejecutar",
    "w  Hot Reload",
    "i  Reiniciar",
    "x  Detener",
    "o  Mostrar u ocultar panel",
    "e  Problema siguiente    F8",
    "d  Depurar o continuar   F5",
    "p  Breakpoint            F9",
    "n  Avanzar               F10",
    "l  Entrar                F11",
    "u  Salir de llamada      Shift+F11",
    "a  Adjuntar a PID",
    "v  Ver salida o variables",
    "m  Problemas",
];
const CHECK: &str = "return {#vim.fn.getbufinfo({bufmodified=1}),VisualVimBreakpoints(false)}";
const SAVE: &str =
    "vim.cmd('wall'); return {#vim.fn.getbufinfo({bufmodified=1}),VisualVimBreakpoints(false)}";
const OPEN: &str = r#"
local file, line, col = ...
local buf = vim.fn.bufadd(file)
vim.fn.bufload(buf)
vim.bo[buf].buflisted = true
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
    pub shell: crate::shell::Shell,
    visible: bool,
    focus: bool,
    menu: Option<usize>,
    pending: Option<Task>,
    confirm: bool,
    problems: Problems,
    selected: Option<usize>,
    offset: usize,
    panel: Rect,
    popup: Rect,
    pid: Option<String>,
    old_panel: Option<bool>,
    show_logs: bool,
    inspection: Inspection,
    filter: Option<String>,
    menu_rows: Vec<Option<usize>>,
    menu_actions: Vec<usize>,
}

impl Tasks {
    pub fn new() -> Self {
        Self {
            visible: true,
            ..Self::default()
        }
    }

    pub fn visible(&self) -> bool {
        self.visible
    }
    pub fn restore_visibility(&mut self, visible: bool) {
        self.visible = visible;
    }
    pub fn show_panel(&mut self) {
        self.visible = true;
    }
    pub fn panel_active(&self) -> bool {
        self.focus || self.shell.focused
    }
    pub fn captures(&self) -> bool {
        self.panel_active() || self.modal()
    }
    pub fn panel_focus(&self) -> Focus {
        if self.shell.focused {
            Focus::Terminal
        } else if !self.focus {
            Focus::Editor
        } else if !self.show_logs && self.runner.output.lock().unwrap().debug.paused {
            self.inspection.focus()
        } else if self.problems.visible(&self.runner.output.lock().unwrap()) {
            Focus::Problems
        } else {
            Focus::Output
        }
    }
    fn note(&mut self, s: &str) {
        self.visible = true;
        self.selected = None;
        self.problems.open = Some(false);
        self.runner.output.lock().unwrap().note(s.into());
    }
    pub fn modal(&self) -> bool {
        self.menu.is_some() || self.confirm || self.pending.is_some() || self.pid.is_some()
    }
    pub fn release_focus(&mut self) {
        self.focus = false;
        self.shell.focused = false;
    }
    pub fn toggle_shell(&mut self) {
        self.visible = true;
        self.focus = false;
        self.shell.focused = !self.shell.focused;
    }
    pub fn shell_input(&mut self, event: &Event) -> bool {
        let consumed = self.shell.input(event);
        if self.shell.focused {
            self.focus = false;
        }
        consumed
    }
    pub fn enabled(&self, session: Session, index: usize) -> bool {
        let idle = session.action.is_none();
        match index {
            0..=2 | 12 => idle,
            3 => {
                !session.stopping
                    && !session.attached()
                    && self
                        .runner
                        .last
                        .as_ref()
                        .is_some_and(|t| !matches!(t.action, Action::Attach(_)))
            }
            4 => !idle && !session.stopping,
            7 => idle || (session.paused && !session.stopping),
            9..=11 => session.paused && !session.stopping,
            _ => true,
        }
    }
    pub fn invoke(&mut self, index: usize, selector: &Selector) -> Effect {
        if !self.enabled(self.runner.session(), index) {
            return Effect::Draw;
        }
        self.menu = None;
        self.release_focus();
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
                self.visible = self.panel.is_empty() && self.shell.area.is_empty();
                self.focus = self.visible;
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
            14 => {
                self.problems.open = Some(true);
                self.show_logs = true;
                self.visible = true;
                self.focus = true;
                return Effect::Draw;
            }
            13 => {
                self.problems.open = Some(false);
                self.show_logs = !self.show_logs;
                self.visible = true;
                return Effect::Draw;
            }
            _ => return self.next_problem(),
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
                self.shell.focused = false;
                self.inspection = Inspection::default();
                self.show_logs = false;
                self.visible = true;
                vec!["at".into(), file.into(), line.into()]
            }
            Cursor::Inspect(path, line) => vec!["inspect".into(), path.into(), line.into()],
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
                self.problems = Problems::default();
                self.show_logs = false;
                self.offset = 0;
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
    fn next_problem(&mut self) -> Effect {
        self.visible = true;
        self.show_logs = true;
        let next = self.problems.next(&self.runner.output.lock().unwrap());
        if let Some(loc) = next {
            self.jump(loc)
        } else {
            self.focus = true;
            Effect::Draw
        }
    }
    pub fn handle(&mut self, event: &Event, selector: &Selector) -> Effect {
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
                    if let Some(&Some(action)) = self.menu_rows.get((m.row - self.popup.y) as usize)
                    {
                        return self.invoke(action, selector);
                    }
                    return Effect::Draw;
                }
                self.menu = None;
            }
            match key {
                Some(Key::Esc) if self.filter.is_some() => self.filter = None,
                Some(Key::Esc | Key::F(6)) => self.menu = None,
                Some(Key::Char('/')) if self.filter.is_none() => self.filter = Some(String::new()),
                Some(Key::Char(c)) if self.filter.is_some() => {
                    self.filter.as_mut().unwrap().push(c)
                }
                Some(Key::Backspace) if self.filter.is_some() => {
                    self.filter.as_mut().unwrap().pop();
                }
                Some(Key::Down | Key::Up) => {
                    let count = self.menu_actions.len();
                    if count > 0 {
                        let current = self
                            .menu_actions
                            .iter()
                            .position(|&i| i == index)
                            .unwrap_or(0);
                        index =
                            (current + if key == Some(Key::Down) { 1 } else { count - 1 }) % count;
                        self.menu = Some(self.menu_actions[index]);
                    }
                }
                Some(Key::Enter) if self.menu_actions.contains(&index) => {
                    return self.invoke(index, selector);
                }
                Some(Key::Char(c)) => {
                    if let Some(i) = ITEMS.iter().position(|item| item.starts_with(c)) {
                        return self.invoke(i, selector);
                    }
                }
                _ => {}
            }
            return Effect::Draw;
        }
        if key == Some(Key::F(6)) {
            let session = self.runner.session();
            self.filter = None;
            self.menu = (0..ITEMS.len()).find(|&i| self.enabled(session, i));
            return Effect::Draw;
        }
        match key {
            Some(Key::F(2)) => return Effect::Editor,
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
            Some(Key::F(8)) => return self.next_problem(),
            Some(Key::F(4)) => {
                self.visible = true;
                self.focus = !self.focus;
                return Effect::Draw;
            }
            _ => {}
        }
        let inside = mouse.is_some_and(|m| self.panel.contains((m.column, m.row).into()));
        let inspection_tabs = {
            let out = self.runner.output.lock().unwrap();
            out.debug.paused && (!self.show_logs || !self.problems.visible(&out))
        };
        let inspecting = inspection_tabs && !self.show_logs;
        if let Some(m) = click
            && inspection_tabs
            && self.visible
            && !self.panel.is_empty()
            && let Some(logs) = self.inspection.header_click(m)
        {
            self.show_logs = logs;
            self.problems.open = Some(false);
            self.focus = true;
            return Effect::Draw;
        }
        if let Some(m) = click
            && !inspection_tabs
            && self.visible
            && !self.panel.is_empty()
            && self.problems.header_click(m)
        {
            self.focus = true;
            return Effect::Draw;
        }
        if self.focus && key == Some(Key::Tab) {
            let out = self.runner.output.lock().unwrap();
            if out.debug.paused {
                self.show_logs = self.inspection.tab(self.show_logs);
                self.problems.open = Some(false);
            } else {
                self.problems.open = Some(!self.problems.visible(&out));
            }
            return Effect::Draw;
        }
        if click.is_some() && !inside {
            self.focus = false;
        }
        if !self.focus && !inside {
            return Effect::Editor;
        }
        if inspecting {
            if click.is_some() && inside {
                self.focus = true;
            }
            if key == Some(Key::Esc) {
                self.focus = false;
            }
            let frame =
                self.inspection
                    .input(&self.runner.output.lock().unwrap().debug, key, mouse);
            if let Some(id) = frame {
                self.runner.control(Control::Frame(id));
            }
            return Effect::Draw;
        }
        if self.problems.visible(&self.runner.output.lock().unwrap()) {
            if key == Some(Key::Esc) {
                self.focus = false;
            }
            if inside && click.is_some() {
                self.focus = true;
            }
            let jump = self
                .problems
                .input(&self.runner.output.lock().unwrap(), key, mouse);
            return jump.map_or(Effect::Draw, |loc| self.jump(loc));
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
                .and_then(|l| l.diagnostic.as_ref()?.location.clone());
            if let Some(loc) = error {
                return self.jump(loc);
            }
        }
        Effect::Draw
    }

    pub fn render(
        &mut self,
        frame: &mut Frame,
        focus: Focus,
        session: Session,
        sizes: crate::layout::Sizes,
    ) {
        let area = frame.area();
        let h = sizes.bottom;
        self.panel = Rect::default();
        self.shell.area = Rect::default();
        if h > 0 {
            let out = self.runner.output.lock().unwrap();
            let y = area.height - 1 - h;
            let focused = matches!(focus, Focus::Problems | Focus::Output);
            let inspecting = out.debug.paused && !self.show_logs;
            let mut output = Rect::new(0, y, area.width, h);
            if area.width >= crate::tree::DOCK_WIDTH && !out.debug.paused {
                let x = if sizes.shell_left {
                    area.width - sizes.output
                } else {
                    sizes.output
                };
                let mut left = Rect::new(0, y, x, h);
                let mut right = Rect::new(x, y, area.width - x, h);
                if ui::framed(area.width, area.height) {
                    left = ui::left_pane(left, area.width);
                    right = ui::inset(right);
                } else {
                    right.x += 1;
                    right.width -= 1;
                    for row in y..y + h {
                        frame.render_widget(
                            Paragraph::new("│").style(ui::theme().secondary),
                            Rect::new(x, row, 1, 1),
                        );
                    }
                }
                let terminal;
                (output, terminal) = if sizes.shell_left {
                    (right, left)
                } else {
                    (left, right)
                };
                if ui::framed(area.width, area.height) {
                    ui::outline(frame, output, focused);
                    ui::outline(frame, terminal, focus == Focus::Terminal);
                }
                self.shell.render(frame, terminal, focus == Focus::Terminal);
            } else if self.shell.focused && !self.modal() {
                self.shell.render(frame, output, focus == Focus::Terminal);
                return;
            }
            let Rect {
                x,
                y,
                width,
                height,
            } = output;
            self.panel = Rect::new(x, y + 1, width, height - 1);
            if !out.debug.paused && !self.problems.visible(&out) && self.panel.height >= 4 {
                self.panel.height -= 1;
                let footer = Rect::new(x, self.panel.bottom(), width, 1);
                let theme = ui::theme();
                frame.render_widget(Block::default().style(theme.bar), footer);
                frame.render_widget(build_summary(&out), footer);
            }
            let count = self.panel.height as usize;
            if inspecting || (out.debug.paused && !self.problems.visible(&out)) {
                self.inspection.render(
                    frame,
                    Rect::new(0, y, area.width, h),
                    &out.debug,
                    focus,
                    self.show_logs,
                );
            } else {
                self.problems
                    .header(frame, Rect::new(x, y, width, 1), &out, focus);
                frame.render_widget(Block::default().style(ui::theme().panel), self.panel);
            }
            if !inspecting && self.problems.visible(&out) {
                self.problems.render(frame, self.panel, &out, focused);
            } else if !inspecting {
                if out.lines.is_empty() {
                    frame.render_widget(
                        Paragraph::new("  F6 Tareas · Ctrl+Mayús+B Compilar")
                            .style(ui::theme().secondary),
                        self.panel,
                    );
                }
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
                    let style = if entry.diagnostic.as_ref().is_some_and(|d| d.warning) {
                        ui::theme().warning
                    } else if entry.stderr || entry.diagnostic.is_some() {
                        ui::theme().error
                    } else if line.starts_with("$ dotnet ") {
                        ui::theme().accent
                    } else if line.starts_with("Finalizado · 0") {
                        ui::theme().run
                    } else if line.starts_with("Falló ·") || line.starts_with("Error de proceso ·")
                    {
                        ui::theme().error
                    } else {
                        ui::theme().panel
                    };
                    ui::list_row(
                        frame,
                        Rect::new(x, y + 1 + (i - self.offset) as u16, width, 1),
                        line,
                        style,
                        i == selected && (focused || self.selected.is_some()),
                        focused,
                    );
                }
            }
        }
        if focus == Focus::Tasks && (self.menu.is_some() || self.confirm || self.pid.is_some()) {
            let mut items = ITEMS;
            items[7] = if session.paused {
                "d  Continuar             F5"
            } else {
                "d  Depurar               F5"
            };
            items[4] = if session.attached() {
                "x  Desconectar"
            } else if session.building {
                "x  Cancelar"
            } else {
                "x  Detener"
            };
            let groups: &[(&str, &[usize])] = &[
                ("Compilación y ejecución", &[0, 1, 2, 3, 4]),
                ("Depuración", &[7, 8, 9, 10, 11, 12]),
                ("Paneles y diagnóstico", &[14, 6, 5, 13]),
            ];
            let mut rows = Vec::new();
            let term = self.filter.as_deref().unwrap_or_default().to_lowercase();
            self.menu_actions.clear();
            for &(group, actions) in groups {
                let mut first = true;
                for &i in actions {
                    if !self.enabled(session, i) || !items[i].to_lowercase().contains(&term) {
                        continue;
                    }
                    if first {
                        rows.push((None, group));
                        first = false;
                    }
                    rows.push((Some(i), items[i]));
                    self.menu_actions.push(i);
                }
            }
            if rows.is_empty() {
                rows.push((None, "Sin coincidencias"));
            }
            let height = area.height.saturating_sub(1).min(if self.menu.is_none() {
                5
            } else {
                rows.len() as u16 + 2
            });
            let width = area.width.min(50);
            let rect = Rect::new(
                (area.width - width) / 2,
                (area.height - height) / 2,
                width,
                height,
            );
            let title = if self.menu.is_some()
                && let Some(term) = &self.filter
            {
                let prefix = if width >= 30 {
                    " Buscar tarea · "
                } else {
                    " / "
                };
                ui::input_line(prefix, term, width.saturating_sub(3)) + " "
            } else {
                " Tareas .NET ".into()
            };
            let mut block = ui::popup(&title);
            if self.menu.is_some() {
                block = block.title_bottom(if self.menu_actions.is_empty() {
                    " Esc volver "
                } else if self.filter.is_some() {
                    " Enter ejecutar · Esc volver "
                } else if width >= 42 {
                    " / Buscar · Enter ejecutar · Esc volver "
                } else {
                    " / Buscar · Enter · Esc "
                });
            }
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
                if !self.menu_actions.contains(&self.menu.unwrap())
                    && let Some(&i) = self.menu_actions.first()
                {
                    self.menu = Some(i);
                }
                let selected = rows
                    .iter()
                    .position(|(action, _)| *action == self.menu)
                    .unwrap_or(0);
                let first = (selected + 1).saturating_sub(self.popup.height.into());
                self.menu_rows.clear();
                for (i, &(action, text)) in rows
                    .iter()
                    .skip(first)
                    .take(self.popup.height.into())
                    .enumerate()
                {
                    self.menu_rows.push(action);
                    let style = if action.is_none() {
                        if self.menu_actions.is_empty() {
                            ui::theme().secondary
                        } else {
                            ui::theme().section
                        }
                    } else {
                        ui::theme().panel
                    };
                    ui::row(
                        frame,
                        Rect::new(self.popup.x, self.popup.y + i as u16, self.popup.width, 1),
                        text,
                        style,
                        action == self.menu,
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyEvent;
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn terminal_and_output_use_independent_areas() {
        let mut tasks = Tasks::new();
        let mut wide = Terminal::new(TestBackend::new(140, 40)).unwrap();
        let panels = crate::layout::Panels::default();
        wide.draw(|f| {
            tasks.render(
                f,
                Focus::Editor,
                Session::default(),
                panels.sizes((140, 40), true),
            )
        })
        .unwrap();
        assert_eq!(tasks.shell.area, Rect::new(71, 30, 68, 8));
        assert_eq!(tasks.panel.right() + 3, tasks.shell.area.x);
        assert_eq!(tasks.panel.bottom(), tasks.shell.area.bottom() - 1);
        assert_eq!(wide.backend().buffer()[(2, 37)].symbol(), "×");
        tasks.toggle_shell();
        let mut narrow = Terminal::new(TestBackend::new(80, 24)).unwrap();
        narrow
            .draw(|f| {
                tasks.render(
                    f,
                    Focus::Terminal,
                    Session::default(),
                    panels.sizes((80, 24), true),
                )
            })
            .unwrap();
        assert_eq!(tasks.shell.area, Rect::new(0, 17, 80, 6));
        assert!(tasks.panel.is_empty());
        tasks.release_focus();
        narrow
            .draw(|f| {
                tasks.render(
                    f,
                    Focus::Editor,
                    Session::default(),
                    panels.sizes((80, 24), true),
                )
            })
            .unwrap();
        assert!(tasks.shell.area.is_empty());
        assert_eq!(tasks.panel.width, 80);
    }

    #[test]
    fn terminal_owns_paste_and_text_only_while_focused() {
        let mut tasks = Tasks::new();
        let paste = Event::Paste("echo prueba".to_owned());
        assert!(!tasks.shell_input(&paste));
        tasks.toggle_shell();
        assert_eq!(tasks.panel_focus(), Focus::Terminal);
        assert!(tasks.shell_input(&paste));
        let key = |code| Event::Key(KeyEvent::new(code, Mods::NONE));
        assert!(tasks.shell_input(&key(Key::Esc)));
        assert_eq!(tasks.panel_focus(), Focus::Editor);
        tasks.toggle_shell();
        assert!(!tasks.shell_input(&key(Key::F(4))));
        assert!(!tasks.captures());
    }
}
