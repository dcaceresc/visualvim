use crate::i18n::tr;
use crate::{
    core::dap::{Control, Cursor, Points},
    core::dotnet::runner::{Action, Location, Runner, Session, Task},
    ui::dialogs::selector::Selector,
    ui::{
        Focus,
        bottom::{Bottom, Panel},
        dialogs::tasks::{ITEMS, TaskDialog},
    },
};
use crossterm::event::{
    Event, KeyCode as Key, KeyEventKind, KeyModifiers as Mods, MouseButton, MouseEventKind as Mouse,
};
use ratatui::Frame;
use rmpv::Value;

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
    pending: Option<Task>,
    pub view: Panel,
    dialog: TaskDialog,
}

impl Tasks {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn visible(&self) -> bool {
        self.view.visible()
    }
    pub fn running_output(&self) -> bool {
        self.view.bottom == Bottom::Output && self.runner.active()
    }
    pub fn hide_panel(&mut self) {
        self.view.bottom = Bottom::Hidden;
        self.release_focus();
    }
    fn show_output(&mut self) {
        self.view.bottom = Bottom::Output;
        self.view.shell.focused = false;
    }
    pub fn focus_output(&mut self) {
        self.show_output();
        self.view.problems.open = Some(false);
        self.view.show_logs = true;
        self.view.focus = true;
    }
    pub fn panel_active(&self) -> bool {
        self.view.focus || self.view.shell.focused
    }
    pub fn captures(&self) -> bool {
        self.panel_active() || self.modal()
    }
    pub fn panel_focus(&self) -> Focus {
        if self.view.shell.focused {
            Focus::Terminal
        } else if !self.view.focus {
            Focus::Editor
        } else if !self.view.show_logs && self.runner.output.lock().unwrap().debug.paused {
            self.view.inspection.focus()
        } else if self
            .view
            .problems
            .visible(&self.runner.output.lock().unwrap())
        {
            Focus::Problems
        } else {
            Focus::Output
        }
    }
    fn note(&mut self, s: &str) {
        self.show_output();
        self.view.selected = None;
        self.view.problems.open = Some(false);
        self.runner.output.lock().unwrap().note(s.into());
    }
    pub fn modal(&self) -> bool {
        self.dialog.menu.is_some()
            || self.dialog.confirm
            || self.pending.is_some()
            || self.dialog.pid.is_some()
    }
    pub fn release_focus(&mut self) {
        self.view.focus = false;
        self.view.shell.focused = false;
    }
    pub fn toggle_shell(&mut self) {
        if self.view.shell.focused {
            self.hide_panel();
        } else {
            self.view.bottom = Bottom::Terminal;
            self.view.focus = false;
            self.view.shell.focused = true;
        }
    }
    pub fn shell_input(&mut self, event: &Event) -> bool {
        let consumed = self.view.shell.input(event);
        if self.view.shell.focused {
            self.view.focus = false;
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
        self.dialog.menu = None;
        self.release_focus();
        let task = match index {
            0 => selector.task(Action::Build),
            1 => selector.task(Action::Run),
            2 => selector.task(Action::Watch),
            3 => self
                .runner
                .last
                .clone()
                .ok_or(tr("No hay una tarea para reiniciar")),
            4 => {
                self.runner.stop();
                return Effect::Draw;
            }
            5 => {
                if self.view.bottom_area.is_empty() {
                    self.focus_output();
                } else {
                    self.hide_panel();
                }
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
                    self.dialog.pid = Some(String::new());
                }
                return Effect::Draw;
            }
            14 => {
                self.view.problems.open = Some(true);
                self.view.show_logs = true;
                self.show_output();
                self.view.focus = true;
                return Effect::Draw;
            }
            13 => {
                self.view.problems.open = Some(false);
                self.view.show_logs = !self.view.show_logs;
                self.show_output();
                return Effect::Draw;
            }
            _ => return self.next_problem(),
        };
        if index != 3 && self.runner.active() {
            self.note(tr("Ya hay una tarea activa. Detén o reinicia desde F6."));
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
                self.view.inspection = Default::default();
                self.view.show_logs = false;
                self.show_output();
                vec!["at".into(), file.into(), line.into()]
            }
            Cursor::Inspect(path, line) => vec!["inspect".into(), path.into(), line.into()],
            Cursor::Clear => vec!["clear".into()],
            Cursor::Restore => {
                self.view.focus = false;
                vec!["restore".into()]
            }
        })
    }
    pub fn reply(&mut self, msg: &Value) {
        if msg[1].as_u64() == Some(POINTS) {
            if msg[2].is_nil() {
                self.update_points(&msg[3]);
            } else {
                self.note(tr("No se pudo colocar la marca"));
            }
            return;
        }
        if msg[1].as_u64() == Some(NAVIGATE) {
            if !msg[2].is_nil() {
                self.note(&tr_format!(
                    "No se pudo abrir la ubicación · {}",
                    "Could not open location · {}",
                    msg[2]
                ));
            }
            return;
        }
        if !msg[2].is_nil() {
            self.pending = None;
            self.note(&format!("Neovim · {}", msg[2]));
        } else if let Some(task) = self.pending.take() {
            if msg[3][0].as_u64() == Some(0) {
                if matches!(task.action, Action::Debug | Action::Attach(_)) {
                    self.update_points(&msg[3][1]);
                }
                self.show_output();
                self.view.selected = None;
                self.view.problems = Default::default();
                self.view.show_logs = false;
                self.view.offset = 0;
                self.runner.start(task);
            } else {
                self.dialog.confirm = true;
                self.pending = Some(task);
            }
        }
    }
    fn jump(&mut self, loc: Location) -> Effect {
        self.view.focus = false;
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
        self.show_output();
        self.view.show_logs = true;
        let next = self.view.problems.next(&self.runner.output.lock().unwrap());
        if let Some(loc) = next {
            self.jump(loc)
        } else {
            self.view.focus = true;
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
        if let Some(pid) = self.dialog.pid.as_mut() {
            match key {
                Some(Key::Char(c)) if c.is_ascii_digit() && pid.len() < 10 => pid.push(c),
                Some(Key::Backspace) => {
                    pid.pop();
                }
                Some(Key::Esc) => self.dialog.pid = None,
                Some(Key::Enter) => {
                    let number = pid.parse::<u32>().ok().filter(|p| *p > 0);
                    self.dialog.pid = None;
                    if let Some(number) = number {
                        match selector.task(Action::Attach(number)) {
                            Ok(task) => {
                                self.pending = Some(task);
                                return Effect::Lua(PREPARE, CHECK, vec![]);
                            }
                            Err(e) => self.note(e),
                        }
                    } else {
                        self.note(tr("PID no válido"));
                    }
                }
                _ => {}
            }
            return Effect::Draw;
        }
        if self.dialog.confirm {
            match key {
                Some(Key::Char('s')) => {
                    self.dialog.confirm = false;
                    return Effect::Lua(PREPARE, SAVE, vec![]);
                }
                Some(Key::Esc | Key::Char('n')) => {
                    self.dialog.confirm = false;
                    self.pending = None;
                }
                _ => {}
            }
            return Effect::Draw;
        }
        if self.pending.is_some() {
            return Effect::Draw;
        }
        if let Some(mut index) = self.dialog.menu {
            if let Some(m) = click {
                if self.dialog.popup.contains((m.column, m.row).into()) {
                    if let Some(&Some(action)) = self
                        .dialog
                        .menu_rows
                        .get((m.row - self.dialog.popup.y) as usize)
                    {
                        return self.invoke(action, selector);
                    }
                    return Effect::Draw;
                }
                self.dialog.menu = None;
            }
            match key {
                Some(Key::Esc) if self.dialog.filter.is_some() => self.dialog.filter = None,
                Some(Key::Esc | Key::F(6)) => self.dialog.menu = None,
                Some(Key::Char('/')) if self.dialog.filter.is_none() => {
                    self.dialog.filter = Some(String::new())
                }
                Some(Key::Char(c)) if self.dialog.filter.is_some() => {
                    self.dialog.filter.as_mut().unwrap().push(c)
                }
                Some(Key::Backspace) if self.dialog.filter.is_some() => {
                    self.dialog.filter.as_mut().unwrap().pop();
                }
                Some(Key::Down | Key::Up) => {
                    let count = self.dialog.menu_actions.len();
                    if count > 0 {
                        let current = self
                            .dialog
                            .menu_actions
                            .iter()
                            .position(|&i| i == index)
                            .unwrap_or(0);
                        index =
                            (current + if key == Some(Key::Down) { 1 } else { count - 1 }) % count;
                        self.dialog.menu = Some(self.dialog.menu_actions[index]);
                    }
                }
                Some(Key::Enter) if self.dialog.menu_actions.contains(&index) => {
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
            self.dialog.filter = None;
            self.dialog.menu = (0..ITEMS.len()).find(|&i| self.enabled(session, i));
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
                if self.view.focus {
                    self.hide_panel();
                } else {
                    self.show_output();
                    self.view.focus = true;
                }
                return Effect::Draw;
            }
            _ => {}
        }
        let inside = mouse.is_some_and(|m| self.view.panel.contains((m.column, m.row).into()));
        let inspection_tabs = {
            let out = self.runner.output.lock().unwrap();
            out.debug.paused && (!self.view.show_logs || !self.view.problems.visible(&out))
        };
        let inspecting = inspection_tabs && !self.view.show_logs;
        if let Some(m) = click
            && inspection_tabs
            && self.view.bottom == Bottom::Output
            && !self.view.panel.is_empty()
            && let Some(logs) = self.view.inspection.header_click(m)
        {
            self.view.show_logs = logs;
            self.view.problems.open = Some(false);
            self.view.focus = true;
            return Effect::Draw;
        }
        if let Some(m) = click
            && !inspection_tabs
            && self.view.bottom == Bottom::Output
            && !self.view.panel.is_empty()
            && self.view.problems.header_click(m)
        {
            self.view.focus = true;
            return Effect::Draw;
        }
        if self.view.focus && key == Some(Key::Tab) {
            let out = self.runner.output.lock().unwrap();
            if out.debug.paused {
                self.view.show_logs = self.view.inspection.tab(self.view.show_logs);
                self.view.problems.open = Some(false);
            } else {
                self.view.problems.open = Some(!self.view.problems.visible(&out));
            }
            return Effect::Draw;
        }
        if click.is_some() && !inside {
            self.view.focus = false;
        }
        if !self.view.focus && !inside {
            return Effect::Editor;
        }
        if inspecting {
            if click.is_some() && inside {
                self.view.focus = true;
            }
            if key == Some(Key::Esc) {
                self.view.focus = false;
            }
            let frame =
                self.view
                    .inspection
                    .input(&self.runner.output.lock().unwrap().debug, key, mouse);
            if let Some(id) = frame {
                self.runner.control(Control::Frame(id));
            }
            return Effect::Draw;
        }
        if self
            .view
            .problems
            .visible(&self.runner.output.lock().unwrap())
        {
            if key == Some(Key::Esc) {
                self.view.focus = false;
            }
            if inside && click.is_some() {
                self.view.focus = true;
            }
            let jump = self
                .view
                .problems
                .input(&self.runner.output.lock().unwrap(), key, mouse);
            return jump.map_or(Effect::Draw, |loc| self.jump(loc));
        }
        let len = self.runner.output.lock().unwrap().lines.len();
        let last = len.saturating_sub(1);
        let current = self.view.selected.unwrap_or(last).min(last);
        if inside && let Some(m) = mouse {
            match m.kind {
                Mouse::Down(MouseButton::Left) => {
                    self.view.focus = true;
                    self.view.selected =
                        Some((self.view.offset + usize::from(m.row - self.view.panel.y)).min(last));
                }
                Mouse::ScrollUp => self.view.selected = Some(current.saturating_sub(3)),
                Mouse::ScrollDown => self.view.selected = Some((current + 3).min(last)),
                _ => return Effect::Draw,
            }
        } else {
            match key {
                Some(Key::Esc) => {
                    self.view.focus = false;
                    return Effect::Draw;
                }
                Some(Key::Up | Key::Char('k')) => {
                    self.view.selected = Some(current.saturating_sub(1))
                }
                Some(Key::Down | Key::Char('j')) => {
                    self.view.selected = Some((current + 1).min(last))
                }
                Some(Key::Home) => self.view.selected = Some(0),
                Some(Key::End) => self.view.selected = None,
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
                .get(self.view.selected.unwrap_or(last))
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
        sizes: crate::ui::layout::Sizes,
    ) {
        self.view.render(frame, focus, &self.runner.output, sizes);
        if focus == Focus::Tasks {
            let enabled = std::array::from_fn(|i| self.enabled(session, i));
            self.dialog.render(frame, session, enabled);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyEvent;
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn bottom_views_are_hidden_at_start_and_share_the_whole_width() {
        for (w, h, inner) in [(140, 40, 138), (80, 24, 80)] {
            let mut tasks = Tasks::new();
            let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
            let panels = crate::ui::layout::Panels::default();
            let mut draw = |tasks: &mut Tasks| {
                let sizes = panels.sizes((w, h), tasks.visible());
                term.draw(|f| tasks.render(f, tasks.panel_focus(), Session::default(), sizes))
                    .unwrap();
            };
            draw(&mut tasks);
            assert!(tasks.view.bottom_area.is_empty());
            tasks.focus_output();
            draw(&mut tasks);
            assert_eq!(tasks.view.panel.width, inner);
            assert!(tasks.view.shell.area.is_empty());
            tasks.toggle_shell();
            tasks.release_focus();
            draw(&mut tasks);
            assert!(tasks.view.panel.is_empty());
            assert_eq!(tasks.view.shell.area.width, inner);
            tasks.show_output();
            draw(&mut tasks);
            assert_eq!(tasks.view.panel.width, inner);
            assert!(tasks.view.shell.area.is_empty());
        }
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
