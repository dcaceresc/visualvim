use crate::{
    Message,
    search::{self, Hit, Query, Results},
    selector::Selector,
    tasks::{Effect, Tasks},
    tree::Tree,
    workspace::name,
};
use crossterm::event::{
    Event, KeyCode as Key, KeyEventKind, KeyModifiers as Mods, MouseButton, MouseEventKind as Mouse,
};
use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Stylize},
    widgets::{Block, Clear},
};
use rmpv::Value;
use std::{
    path::{Path, PathBuf},
    sync::mpsc::{Sender, SyncSender},
};
use unicode_width::UnicodeWidthStr;

pub const FILE: u64 = 10;
struct Tab {
    id: u64,
    path: PathBuf,
    modified: bool,
    active: bool,
    conflict: bool,
}
#[derive(Clone, Copy)]
enum Button {
    Tree,
    Files,
    Text,
    Run,
    Debug,
    Stop,
    Restart,
    Select(u64),
    Close(u64),
    Compare(u64),
}
struct Search {
    text: bool,
    term: String,
    hits: Vec<Hit>,
    index: usize,
    bounds: Rect,
    offset: usize,
    status: String,
    enter_pending: bool,
}
pub struct Navigation {
    pub tree: Tree,
    tabs: Vec<Tab>,
    buttons: Vec<(Rect, Button)>,
    search: Option<Search>,
    tx: Sender<Query>,
    revision: u64,
    pub editor: Rect,
    pub warning: Option<String>,
}
fn file(action: &str, target: Value, line: u64, column: u64) -> Effect {
    Effect::Lua(
        FILE,
        "return VisualVimFile(...)",
        vec![action.into(), target, line.into(), column.into()],
    )
}
fn open(path: &Path, line: u64, column: u64) -> Effect {
    file("open", path.to_string_lossy().as_ref().into(), line, column)
}
fn label(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect()
}

impl Navigation {
    pub fn new(root: PathBuf, tx: SyncSender<Message>) -> Self {
        Self {
            tree: Tree::new(root.clone()),
            tx: search::worker(root, tx),
            tabs: vec![],
            buttons: vec![],
            search: None,
            revision: 0,
            editor: Rect::default(),
            warning: None,
        }
    }
    pub fn tabs(&mut self, value: &Value) {
        self.tabs = value
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|v| {
                Some(Tab {
                    id: v[0].as_u64()?,
                    path: v[1].as_str()?.into(),
                    modified: v[2].as_bool()?,
                    active: v[3].as_bool()?,
                    conflict: v[4].as_bool()?,
                })
            })
            .collect();
    }
    pub fn layout(&mut self, size: (u16, u16), panel: u16) -> Rect {
        let (w, h) = size;
        let h = h.saturating_sub(panel + 1);
        let top = if h >= 5 { 2 } else { 0 };
        self.tree.area = self.tree.layout(w, h.saturating_sub(top));
        self.tree.area.y = top;
        let sidebar = if w >= 72 { self.tree.area.width } else { 0 };
        self.editor = Rect::new(0, top, w.saturating_sub(sidebar), h.saturating_sub(top));
        self.editor
    }
    pub fn captures(&self) -> bool {
        self.search.is_some() || self.tree.focus
    }
    fn query(&mut self) {
        let s = self.search.as_mut().unwrap();
        s.enter_pending = false;
        self.revision += 1;
        s.hits.clear();
        s.index = 0;
        s.offset = 0;
        if s.text && s.term.is_empty() {
            s.status = "Escribe el texto que buscas".into();
            return;
        }
        s.status = "Buscando…".into();
        let _ = self.tx.send(Query {
            id: self.revision,
            text: s.text,
            term: s.term.clone(),
        });
    }
    pub fn results(&mut self, result: Results) -> Option<Effect> {
        if let Some(s) = &mut self.search
            && self.revision == result.id
        {
            match result.items {
                Ok(items) => {
                    if s.enter_pending
                        && let Some(hit) = items.first()
                    {
                        self.search = None;
                        return Some(open(&hit.path, hit.line, hit.column));
                    }
                    s.hits = items;
                    s.status = if s.hits.is_empty() {
                        "Sin resultados".into()
                    } else {
                        String::new()
                    };
                }
                Err(e) => s.status = format!("Revisa ripgrep (rg) · {e}"),
            }
        }
        None
    }
    fn button(&mut self, b: Button, tasks: &mut Tasks, selector: &Selector) -> Effect {
        self.tree.focus = false;
        tasks.release_focus();
        match b {
            Button::Tree => {
                self.tree.visible = self.tree.area.is_empty();
                self.tree.focus = self.tree.visible;
            }
            Button::Files | Button::Text => {
                self.search = Some(Search {
                    text: matches!(b, Button::Text),
                    term: String::new(),
                    hits: vec![],
                    index: 0,
                    bounds: Rect::default(),
                    offset: 0,
                    status: String::new(),
                    enter_pending: false,
                });
                self.query();
            }
            Button::Select(id) => return file("select", id.into(), 0, 0),
            Button::Close(id) => return file("close", id.into(), 0, 0),
            Button::Compare(id) => return file("compare", id.into(), 0, 0),
            Button::Run => return tasks.invoke(1, selector),
            Button::Restart => return tasks.invoke(3, selector),
            Button::Stop => return tasks.invoke(4, selector),
            Button::Debug => return tasks.invoke(7, selector),
        }
        Effect::Draw
    }
    fn search_input(&mut self, key: Option<Key>, event: &Event) -> Effect {
        let s = self.search.as_mut().unwrap();
        let last = s.hits.len().saturating_sub(1);
        match (key, event) {
            (Some(Key::Esc), _) => self.search = None,
            (Some(Key::Up), _) => s.index = s.index.saturating_sub(1),
            (Some(Key::Down), _) => s.index = (s.index + 1).min(last),
            (Some(Key::Enter), _) => {
                if let Some(hit) = s.hits.get(s.index) {
                    let action = open(&hit.path, hit.line, hit.column);
                    self.search = None;
                    return action;
                }
                s.enter_pending = true;
            }
            (Some(Key::Char(c)), _) => {
                s.term.push(c);
                self.query();
            }
            (Some(Key::Backspace), _) => {
                s.term.pop();
                self.query();
            }
            (_, Event::Paste(text)) => {
                s.term.push_str(text.lines().next().unwrap_or_default());
                self.query();
            }
            (_, Event::Mouse(m)) => match m.kind {
                Mouse::ScrollUp => s.index = s.index.saturating_sub(3),
                Mouse::ScrollDown => s.index = (s.index + 3).min(last),
                Mouse::Down(MouseButton::Left) if s.bounds.contains((m.column, m.row).into()) => {
                    let index = s.offset + (m.row - s.bounds.y) as usize;
                    if let Some(hit) = s.hits.get(index) {
                        let action = open(&hit.path, hit.line, hit.column);
                        self.search = None;
                        return action;
                    }
                }
                _ => {}
            },
            _ => {}
        }
        Effect::Draw
    }
    pub fn handle(
        &mut self,
        event: &Event,
        tasks: &mut Tasks,
        selector: &Selector,
    ) -> Option<Effect> {
        let (key, mods) = match event {
            Event::Key(k) if k.kind != KeyEventKind::Release => (Some(k.code), k.modifiers),
            _ => (None, Mods::NONE),
        };
        if self.search.is_some() {
            return Some(self.search_input(key, event));
        }
        if key.is_some() {
            self.warning = None;
        }
        match key {
            Some(Key::F(1)) => {
                if !self.tree.focus && !self.tree.area.is_empty() {
                    tasks.release_focus();
                    self.tree.focus = true;
                    return Some(Effect::Draw);
                }
                return Some(self.button(Button::Tree, tasks, selector));
            }
            Some(Key::F(3)) => return Some(self.button(Button::Files, tasks, selector)),
            Some(Key::F(7)) => return Some(self.button(Button::Text, tasks, selector)),
            Some(Key::Char('p')) if mods.contains(Mods::CONTROL) => {
                return Some(self.button(Button::Files, tasks, selector));
            }
            Some(Key::PageUp | Key::PageDown)
                if mods.contains(Mods::CONTROL) && !self.tabs.is_empty() =>
            {
                let index = self.tabs.iter().position(|t| t.active).unwrap_or(0);
                let count = self.tabs.len();
                let next = (index
                    + if key == Some(Key::PageDown) {
                        1
                    } else {
                        count - 1
                    })
                    % count;
                return Some(self.button(Button::Select(self.tabs[next].id), tasks, selector));
            }
            _ => {}
        }
        let mut activate = None;
        if let Event::Mouse(m) = event {
            if m.row == 1
                && self.editor.y > 0
                && matches!(m.kind, Mouse::ScrollUp | Mouse::ScrollDown)
                && !self.tabs.is_empty()
            {
                let index = self.tabs.iter().position(|t| t.active).unwrap_or(0);
                let next = if m.kind == Mouse::ScrollDown {
                    (index + 1) % self.tabs.len()
                } else {
                    (index + self.tabs.len() - 1) % self.tabs.len()
                };
                return Some(self.button(Button::Select(self.tabs[next].id), tasks, selector));
            }
            if m.kind == Mouse::Down(MouseButton::Left) {
                self.warning = None;
                if let Some((_, b)) = self
                    .buttons
                    .iter()
                    .find(|(r, _)| r.contains((m.column, m.row).into()))
                {
                    return Some(self.button(*b, tasks, selector));
                }
            }
            if self.tree.area.contains((m.column, m.row).into()) {
                if m.kind == Mouse::Down(MouseButton::Left)
                    && m.row == self.tree.area.y
                    && m.column >= self.tree.area.right().saturating_sub(3)
                {
                    return Some(self.button(Button::Tree, tasks, selector));
                }
                match m.kind {
                    Mouse::Down(MouseButton::Left) => {
                        self.tree.focus = true;
                        tasks.release_focus();
                        activate = Some(Some(m.row));
                    }
                    Mouse::ScrollUp => self.tree.step(-3),
                    Mouse::ScrollDown => self.tree.step(3),
                    _ => {}
                }
            } else {
                if m.row < self.editor.y {
                    return Some(Effect::Draw);
                }
                if matches!(m.kind, Mouse::Down(_)) {
                    self.tree.focus = false;
                }
                return None;
            }
        } else if self.tree.focus {
            match key {
                Some(Key::Up | Key::Char('k')) => self.tree.step(-1),
                Some(Key::Down | Key::Char('j')) => self.tree.step(1),
                Some(Key::Backspace | Key::Left | Key::Char('h')) => self.tree.collapse(),
                Some(Key::Tab) => self.tree.switch(),
                Some(Key::Enter | Key::Right | Key::Char('l')) => activate = Some(None),
                Some(Key::Esc) => self.tree.focus = false,
                Some(Key::F(_) | Key::Char(':')) => {
                    self.tree.focus = false;
                    return None;
                }
                _ => {}
            }
        } else {
            return None;
        }
        if let Some(y) = activate
            && let Some(path) = self.tree.activate(y)
        {
            self.tree.focus = false;
            return Some(open(&path, 0, 0));
        }
        Some(Effect::Draw)
    }
    pub fn render(&mut self, f: &mut Frame) {
        self.buttons.clear();
        let width = f.area().width;
        let bg = Color::Rgb(29, 33, 49);
        if self.editor.y > 0 && f.area().height >= 2 {
            let compact = width < 81;
            let tools = [
                (" F1 Árbol ", " F1 ", Button::Tree),
                (" F3 Archivos ", " F3 ", Button::Files),
                (" F7 Texto ", " F7 ", Button::Text),
                (" ▶ Ejecutar ", " ▶ ", Button::Run),
                (" F5 Depurar ", " F5 ", Button::Debug),
                (" ■ Detener ", " ■ ", Button::Stop),
                (" ↻ Reiniciar ", " ↻ ", Button::Restart),
            ];
            f.render_widget(Block::default().bg(bg), Rect::new(0, 0, width, 2));
            let mut x = 0;
            for (full, small, b) in tools {
                let text = if !compact {
                    full
                } else if width >= 53 {
                    match b {
                        Button::Tree => " F1 Árbol ",
                        Button::Files => " F3 Archivos ",
                        Button::Text => " F7 Texto ",
                        Button::Debug => " F5 Depurar ",
                        _ => small,
                    }
                } else {
                    small
                };
                let w = text.width() as u16;
                if x + w > width {
                    break;
                }
                let r = Rect::new(x, 0, w, 1);
                self.buttons.push((r, b));
                let text = match b {
                    Button::Run | Button::Debug => text.light_green(),
                    Button::Stop => text.light_red(),
                    _ => text.light_cyan(),
                };
                f.render_widget(text, r);
                x += w;
            }
            if let Some(msg) = &self.warning {
                f.render_widget(msg.as_str().light_red(), Rect::new(0, 1, width, 1));
            } else {
                let active = self.tabs.iter().position(|t| t.active).unwrap_or(0);
                let slot = width.clamp(1, 25);
                let count = (width / slot).max(1) as usize;
                let first = (active + 1).saturating_sub(count);
                for (j, tab) in self.tabs.iter().skip(first).take(count).enumerate() {
                    let x = j as u16 * slot;
                    let rect = Rect::new(x, 1, slot, 1);
                    self.buttons.push((rect, Button::Select(tab.id)));
                    let title = if tab.path.as_os_str().is_empty() {
                        "Sin nombre"
                    } else {
                        name(&tab.path)
                    };
                    let title =
                        format!(" {}{}", if tab.modified { "* " } else { "" }, label(title));
                    f.render_widget(
                        if tab.active {
                            title.black().on_light_blue()
                        } else {
                            title.white()
                        },
                        rect,
                    );
                    if slot >= 5 {
                        let close = Rect::new(x + slot - 3, 1, 3, 1);
                        self.buttons.insert(0, (close, Button::Close(tab.id)));
                        f.render_widget(" × ", close);
                    }
                    if tab.conflict && slot >= 11 {
                        let compare = Rect::new(x + slot - 10, 1, 7, 1);
                        self.buttons.insert(0, (compare, Button::Compare(tab.id)));
                        f.render_widget(" ! Ver ".black().on_yellow(), compare);
                    }
                }
            }
        }
        self.tree.render(
            f,
            self.tabs
                .iter()
                .find(|t| t.active)
                .map(|t| t.path.as_path()),
        );
    }
    pub fn render_search(&mut self, f: &mut Frame) {
        if let Some(s) = &mut self.search {
            let width = f.area().width;
            let height = f.area().height.saturating_sub(1).min(18);
            let w = width.min(98);
            let rect = Rect::new((width - w) / 2, (f.area().height - height) / 2, w, height);
            let title = if s.text {
                " Buscar texto · F7 "
            } else {
                " Buscar archivo · F3 "
            };
            let block = Block::bordered()
                .title(title)
                .title_bottom(" Enter abrir · Esc cerrar ");
            let inner = block.inner(rect);
            f.render_widget(Clear, rect);
            f.render_widget(block, rect);
            if inner.is_empty() {
                return;
            }
            f.render_widget(
                format!("> {}▏", s.term).cyan(),
                Rect::new(inner.x, inner.y, inner.width, 1),
            );
            s.bounds = Rect::new(inner.x, inner.y + 1, inner.width, inner.height - 1);
            if s.hits.is_empty() {
                f.render_widget(s.status.as_str().yellow(), s.bounds);
            }
            let count = s.bounds.height as usize;
            s.offset = s
                .offset
                .min(s.index)
                .max((s.index + 1).saturating_sub(count));
            for (i, h) in s.hits.iter().enumerate().skip(s.offset).take(count) {
                let line = label(&h.label);
                f.render_widget(
                    if i == s.index {
                        line.black().on_cyan()
                    } else {
                        line.white()
                    },
                    Rect::new(inner.x, s.bounds.y + (i - s.offset) as u16, inner.width, 1),
                );
            }
        }
    }
}
