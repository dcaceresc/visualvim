use crate::i18n::tr;
mod documents;
use crate::ui::dialogs::search::Search;
mod palette;
use crate::{
    app::tasks::{Effect, Tasks},
    core::workspace::search::{self, Query, Results},
    event::Message,
    ui::bars::Hit as Control,
    ui::explorer::Tree,
    ui::{self, Focus},
};
use crossterm::event::{
    Event, KeyCode as Key, KeyEventKind, KeyModifiers as Mods, MouseButton, MouseEventKind as Mouse,
};
use documents::OpenList;
pub use palette::{Choice, Mode};
use ratatui::{Frame, layout::Rect};
use rmpv::Value;
use std::{
    path::{Path, PathBuf},
    sync::mpsc::{Sender, SyncSender},
};

pub const FILE: u64 = 10;
struct Tab {
    id: u64,
    path: PathBuf,
    title: String,
    language: String,
    modified: bool,
    active: bool,
    pinned: bool,
    in_group: bool,
    conflict: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Button {
    Tree,
    Files,
    Text,
    Select(u64),
    Manage(u64),
    Move(u64, u64),
    Pin(u64),
    CloseOthers(u64),
    CloseSaved,
    Close(u64),
    Compare(u64),
    Documents,
}
pub struct Navigation {
    pub tree: Tree,
    tabs: Vec<Tab>,
    pub groups: u64,
    buttons: Vec<(Rect, Button)>,
    documents: Option<OpenList>,
    search: Option<Search>,
    tx: Sender<Query>,
    previews: Sender<search::PreviewRequest>,
    root: PathBuf,
    revision: u64,
    pub editor: Rect,
    pub completing: bool,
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
pub(in crate::ui) fn label(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect()
}

impl Navigation {
    pub fn new(root: PathBuf, tx: SyncSender<Message>) -> Self {
        Self {
            tree: Tree::new(root.clone()),
            previews: search::previews(tx.clone()),
            tx: search::worker(root.clone(), tx),
            root,
            tabs: vec![],
            groups: 0,
            buttons: vec![],
            documents: None,
            search: None,
            revision: 0,
            editor: Rect::default(),
            completing: false,
            warning: None,
        }
    }
    pub fn session_tabs(&self, root: &Path) -> serde_json_lenient::Value {
        serde_json_lenient::Value::Array(
            self.tabs
                .iter()
                .filter(|tab| tab.path.starts_with(root) && tab.path.is_file())
                .map(|tab| serde_json_lenient::json!([tab.id, tab.path, tab.pinned]))
                .collect(),
        )
    }

    pub fn restore_order(&mut self, saved: &serde_json_lenient::Value) {
        let order: std::collections::HashMap<_, _> = saved
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
            .filter_map(|(i, t)| Some((Path::new(t[1].as_str()?), (i, t[2] == true))))
            .collect();
        for tab in &mut self.tabs {
            tab.pinned = order.get(tab.path.as_path()).is_some_and(|(_, p)| *p);
        }
        self.tabs.sort_by_key(|t| {
            (
                !t.pinned,
                order.get(t.path.as_path()).map_or(usize::MAX, |(i, _)| *i),
            )
        });
    }

    pub fn tabs(&mut self, value: &Value) {
        let previous: std::collections::HashMap<_, _> = self
            .tabs
            .iter()
            .enumerate()
            .map(|(i, t)| (t.id, (i, t.pinned)))
            .collect();
        let selected = self
            .documents
            .as_ref()
            .and_then(|list| self.tabs.get(list.index))
            .map(|t| t.id);
        self.tabs = value
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|v| {
                let id = v[0].as_u64()?;
                Some(Tab {
                    id,
                    pinned: previous.get(&id).is_some_and(|(_, p)| *p),
                    path: v[1].as_str()?.into(),
                    title: String::new(),
                    language: documents::language(v[5].as_str().unwrap_or_default()),
                    modified: v[2].as_bool()?,
                    active: v[3].as_bool()?,
                    in_group: v[6].as_bool().unwrap_or(true),
                    conflict: v[4].as_bool()?,
                })
            })
            .collect();
        // Neovim publishes buffers in creation order. Retain the user's order across updates.
        self.tabs
            .sort_by_key(|t| previous.get(&t.id).map_or(usize::MAX, |(i, _)| *i));
        if let Some(list) = &mut self.documents
            && let Some(index) = self.tabs.iter().position(|t| Some(t.id) == selected)
        {
            list.index = index;
        }
        documents::titles(&mut self.tabs);
        self.tree.reveal(
            self.tabs
                .iter()
                .find(|t| t.active)
                .map(|t| t.path.as_path()),
        );
        if self.tabs.is_empty() {
            self.documents = None;
        }
    }
    pub fn has_changes(&self) -> bool {
        self.tabs.iter().any(|tab| tab.modified)
    }
    pub fn active_path(&self) -> Option<&Path> {
        self.tabs
            .iter()
            .find(|t| t.active && !t.path.as_os_str().is_empty())
            .map(|t| t.path.as_path())
    }

    pub fn untitled(&self) -> bool {
        self.tabs
            .iter()
            .all(|t| t.path.as_os_str().is_empty() && !t.modified)
    }
    pub fn layout(&mut self, size: (u16, u16), sizes: crate::ui::layout::Sizes) -> Rect {
        let (w, h) = size;
        let h = h.saturating_sub(sizes.bottom + 1);
        let top = if h >= 5 { 2 } else { 0 };
        // The docked tree shares its header row with the document tabs.
        let tree_top = if w >= crate::ui::explorer::DOCK_WIDTH {
            top / 2
        } else {
            top
        };
        self.tree.area = self.tree.layout(w, h.saturating_sub(tree_top), sizes.tree);
        self.tree.area.y = tree_top;
        let sidebar = if w >= crate::ui::explorer::DOCK_WIDTH {
            self.tree.area.width
        } else {
            0
        };
        let right = sizes.tree_right && sidebar > 0;
        if right {
            self.tree.area.x = w - sidebar;
        }
        self.editor = Rect::new(
            if right { 0 } else { sidebar },
            top,
            w.saturating_sub(sidebar),
            h.saturating_sub(top),
        );
        if ui::framed(w, size.1) {
            if right {
                self.editor = ui::left_pane(self.editor, w);
                self.tree.area = ui::inset(self.tree.area);
            } else {
                self.editor = ui::inset(self.editor);
                self.tree.area = ui::left_pane(self.tree.area, w);
            }
        }
        self.editor
    }
    pub fn focus(&self) -> Option<Focus> {
        if self.documents.is_some() {
            Some(Focus::Documents)
        } else if self.search.is_some() {
            Some(Focus::Search)
        } else {
            self.tree.focus.then_some(Focus::Tree)
        }
    }
    fn query(&mut self) {
        let s = self.search.as_mut().unwrap();
        s.enter_pending = false;
        s.preview = None;
        s.requested = None;
        self.revision += 1;
        s.hits.clear();
        s.index = 0;
        s.offset = 0;
        s.choices.clear();
        s.symbol_version = None;
        if s.mode.local() {
            return;
        }
        if s.mode == Mode::Text && s.term.is_empty() {
            s.status = tr("Escribe el texto que buscas").into();
            return;
        }
        s.status = tr("Buscando…").into();
        let _ = self.tx.send(Query {
            id: self.revision,
            text: s.mode == Mode::Text,
            term: s.term.clone(),
        });
    }
    pub fn preview(&mut self, p: search::Preview) {
        if let Some(s) = &mut self.search
            && p.revision == self.revision
            && s.requested == Some(p.index)
        {
            s.preview = Some(p);
        }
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
                        tr("Sin resultados").into()
                    } else {
                        String::new()
                    };
                }
                Err(e) => {
                    s.status = tr_format!("Revisa ripgrep (rg) · {e}", "Check ripgrep (rg) · {e}")
                }
            }
        }
        None
    }
    pub fn document_controls(&self) -> impl Iterator<Item = (Rect, Control)> + '_ {
        self.buttons
            .iter()
            .map(|&(rect, b)| (rect, Control::Document(b)))
    }
    pub fn button(&mut self, b: Button, tasks: &mut Tasks) -> Effect {
        self.warning = None;
        if !matches!(b, Button::Files | Button::Text) {
            self.tree.focus = false;
            tasks.release_focus();
        }
        match b {
            Button::Tree => {
                self.tree.visible = self.tree.area.is_empty();
                self.tree.focus = self.tree.visible;
                if self.tree.focus {
                    self.tree.reveal_active();
                }
            }
            Button::Files | Button::Text => {
                self.search = Some(Search {
                    mode: if b == Button::Text {
                        Mode::Text
                    } else {
                        Mode::Files
                    },
                    choices: vec![],
                    symbol_version: None,
                    term: String::new(),
                    hits: vec![],
                    index: 0,
                    bounds: Rect::default(),
                    controls: vec![],
                    offset: 0,
                    status: String::new(),
                    enter_pending: false,
                    requested: None,
                    preview: None,
                });
                self.query();
            }
            Button::Documents => {
                self.documents = Some(OpenList::new(&self.tabs));
            }
            Button::Manage(id) => {
                if let Some(index) = self.tabs.iter().position(|t| t.id == id) {
                    self.documents = Some(OpenList::at(index));
                }
            }
            Button::Move(from, to) => self.move_tab(from, to),
            Button::Pin(id) => self.pin_tab(id),
            Button::CloseOthers(_) | Button::CloseSaved => return self.close_group(b),
            Button::Select(id) => {
                self.documents = None;
                return file("select", id.into(), 0, 0);
            }
            Button::Close(id) => {
                self.documents = None;
                return file("close", id.into(), 0, 0);
            }
            Button::Compare(id) => return file("compare", id.into(), 0, 0),
        }
        Effect::Draw
    }
    pub fn search_controls(&self) -> impl Iterator<Item = (Rect, Control)> + '_ {
        self.search.iter().flat_map(|s| s.controls.iter().copied())
    }
    pub fn open_result(&mut self, revision: u64, index: usize) -> Effect {
        if revision == self.revision
            && let Some(hit) = self.search.as_ref().and_then(|s| s.hits.get(index))
        {
            let action = open(&hit.path, hit.line, hit.column);
            self.search = None;
            return action;
        }
        Effect::Draw
    }
    fn search_input(&mut self, key: Option<Key>, event: &Event) -> Effect {
        let s = self.search.as_mut().unwrap();
        let last = s.len().saturating_sub(1);
        let page = usize::from(s.bounds.height.max(1));
        match (key, event) {
            (Some(Key::Esc), _) => self.search = None,
            (Some(Key::Tab | Key::BackTab), _) => {
                s.mode = s.mode.cycle(key == Some(Key::BackTab));
                self.query();
            }
            (Some(Key::Char('p')), Event::Key(k)) if k.modifiers == Mods::CONTROL => {
                if s.mode != Mode::Files {
                    s.mode = Mode::Files;
                    self.query();
                }
            }
            (Some(Key::F(3 | 7)), _) => {
                let mode = if key == Some(Key::F(7)) {
                    Mode::Text
                } else {
                    Mode::Files
                };
                if s.mode != mode {
                    s.mode = mode;
                    self.query();
                }
            }
            (Some(Key::Home), _) => s.index = 0,
            (Some(Key::End), _) => s.index = last,
            (Some(Key::PageUp), _) => s.index = s.index.saturating_sub(page),
            (Some(Key::PageDown), _) => s.index = (s.index + page).min(last),
            (Some(Key::Up), _) => s.index = s.index.saturating_sub(1),
            (Some(Key::Down), _) => s.index = (s.index + 1).min(last),
            (Some(Key::Enter), _) => {
                if !s.hits.is_empty() {
                    let index = s.index;
                    return self.open_result(self.revision, index);
                }
                s.enter_pending = true;
            }
            (Some(Key::Char('u')), Event::Key(k)) if k.modifiers == Mods::CONTROL => {
                s.term.clear();
                self.query();
            }
            (Some(Key::Char(_)), Event::Key(k))
                if k.modifiers.intersects(Mods::CONTROL | Mods::ALT) => {}
            (Some(Key::Char(c)), _) => {
                s.term.push(c);
                self.query();
            }
            (Some(Key::Backspace), _) => {
                use unicode_segmentation::UnicodeSegmentation;
                if let Some((start, _)) = s.term.grapheme_indices(true).next_back() {
                    s.term.truncate(start);
                }
                self.query();
            }
            (_, Event::Paste(text)) => {
                s.term.push_str(text.lines().next().unwrap_or_default());
                self.query();
            }
            (_, Event::Mouse(m)) => match m.kind {
                Mouse::ScrollUp => s.index = s.index.saturating_sub(3),
                Mouse::ScrollDown => s.index = (s.index + 3).min(last),
                _ => {}
            },
            _ => {}
        }
        Effect::Draw
    }
    fn cycle_group_tab(&mut self, forward: bool, tasks: &mut Tasks) -> Effect {
        let tabs: Vec<_> = self.tabs.iter().filter(|t| t.in_group).collect();
        let Some(index) = tabs.iter().position(|t| t.active) else {
            return Effect::Draw;
        };
        let offset = if forward { 1 } else { tabs.len() - 1 };
        let id = tabs[(index + offset) % tabs.len()].id;
        self.button(Button::Select(id), tasks)
    }
    pub fn handle(&mut self, event: &Event, tasks: &mut Tasks) -> Option<Effect> {
        let (key, mods) = match event {
            Event::Key(k) if k.kind != KeyEventKind::Release => (Some(k.code), k.modifiers),
            _ => (None, Mods::NONE),
        };
        if self.documents.is_some() {
            return Some(self.document_input(key, event, tasks));
        }
        if self.search.is_some() {
            return Some(self.search_input(key, event));
        }
        if key.is_some() {
            self.warning = None;
        }
        match key {
            Some(Key::Char('o')) if mods.contains(Mods::ALT) && !self.tabs.is_empty() => {
                return Some(self.button(Button::Documents, tasks));
            }
            Some(Key::F(1)) => {
                if !self.tree.focus && !self.tree.area.is_empty() {
                    tasks.release_focus();
                    self.tree.focus = true;
                    return Some(Effect::Draw);
                }
                return Some(self.button(Button::Tree, tasks));
            }
            Some(Key::F(3)) => return Some(self.button(Button::Files, tasks)),
            Some(Key::F(7)) => return Some(self.button(Button::Text, tasks)),
            Some(Key::Char('p'))
                if mods.contains(Mods::CONTROL)
                    && (!self.completing || self.tree.focus || tasks.captures()) =>
            {
                return Some(self.button(Button::Files, tasks));
            }
            Some(Key::PageUp | Key::PageDown)
                if mods.contains(Mods::CONTROL) && !self.tabs.is_empty() =>
            {
                return Some(self.cycle_group_tab(key == Some(Key::PageDown), tasks));
            }
            _ => {}
        }
        let mut activate = None;
        if let Event::Mouse(m) = event {
            if m.row == self.editor.y.saturating_sub(1)
                && m.column >= self.editor.x
                && m.column < self.editor.right()
                && self.editor.y > 0
                && matches!(m.kind, Mouse::ScrollUp | Mouse::ScrollDown)
                && !self.tabs.is_empty()
            {
                return Some(self.cycle_group_tab(m.kind == Mouse::ScrollDown, tasks));
            }
            if m.kind == Mouse::Down(MouseButton::Left) {
                self.warning = None;
            }
            if self.tree.area.contains((m.column, m.row).into()) {
                if m.kind == Mouse::Down(MouseButton::Left)
                    && m.row == self.tree.area.y
                    && m.column >= self.tree.area.right().saturating_sub(3)
                {
                    return Some(self.button(Button::Tree, tasks));
                }
                match m.kind {
                    Mouse::Down(MouseButton::Left) => {
                        self.tree.focus = true;
                        tasks.release_focus();
                        activate = Some(Some((m.column, m.row)));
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
                Some(Key::Char('d')) => self.tree.show(crate::ui::explorer::View::Dependencies),
                Some(Key::Char('n')) => self.tree.show(crate::ui::explorer::View::NuGet),
                Some(Key::Tab) => self.tree.switch(),
                Some(Key::Enter | Key::Right | Key::Char('l')) => activate = Some(None),
                Some(Key::Esc) if self.tree.back() => {}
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
        if let Some(click) = activate
            && let Some((path, line)) = self.tree.activate(click)
        {
            self.tree.focus = false;
            return Some(open(&path, line, 0));
        }
        Some(Effect::Draw)
    }
    pub fn render(&mut self, f: &mut Frame, focus: Focus, welcome: bool) {
        self.buttons.clear();
        if self.editor.y > 2 {
            ui::outline(f, self.tree.area, focus == Focus::Tree);
            let mut content = self.editor;
            content.y -= 1;
            content.height += 1;
            ui::outline(f, content, focus == Focus::Editor);
        }
        if self.editor.y > 0 && f.area().height >= 2 {
            if welcome {
                let (mark, style) = ui::tab(true, focus == Focus::Editor);
                f.render_widget(
                    ratatui::widgets::Block::default().style(ui::theme().panel),
                    Rect::new(self.editor.x, self.editor.y - 1, self.editor.width, 1),
                );
                f.render_widget(
                    ratatui::widgets::Paragraph::new(tr_format!("{mark} Inicio ", "{mark} Home "))
                        .style(style),
                    Rect::new(
                        self.editor.x,
                        self.editor.y - 1,
                        self.editor.width.min(9),
                        1,
                    ),
                );
            } else {
                self.render_tabs(f, focus == Focus::Editor);
            }
        }
        self.tree.render(
            f,
            focus == Focus::Tree,
            self.tabs
                .iter()
                .find(|t| t.active)
                .map(|t| t.path.as_path()),
        );
    }
    pub fn query_text(&self) -> Option<&str> {
        self.search.as_ref().map(|s| s.term.as_str())
    }
    pub fn render_search(&mut self, f: &mut Frame, symbols: &crate::ui::editor::symbols::Symbols) {
        self.render_documents(f);
        if let Some(s) = &mut self.search
            && let Some(request) = s.render(f, symbols, &self.root, self.revision)
        {
            let _ = self.previews.send(request);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resize_restores_dock_and_respects_hidden_tree() {
        let temp = tempfile::tempdir().unwrap();
        let (tx, _) = std::sync::mpsc::sync_channel(1);
        let mut nav = Navigation::new(temp.path().to_owned(), tx);
        let panels = crate::ui::layout::Panels::default();
        let wide = nav.layout((140, 40), panels.sizes((140, 40), true));
        assert_eq!(wide, Rect::new(33, 3, 106, 25));
        assert_eq!(nav.tree.area, Rect::new(1, 2, 29, 26));

        let narrow = nav.layout((80, 24), panels.sizes((80, 24), true));
        assert_eq!(narrow, Rect::new(0, 2, 80, 15));
        assert!(nav.tree.area.is_empty());
        nav.tree.focus = true;
        assert_eq!(nav.layout((80, 24), panels.sizes((80, 24), true)), narrow);
        assert!(narrow.intersects(nav.tree.area));

        assert_eq!(nav.layout((140, 40), panels.sizes((140, 40), true)), wide);
        assert!(!wide.intersects(nav.tree.area));
        nav.tree.visible = false;
        assert_eq!(
            nav.layout((140, 40), panels.sizes((140, 40), false)),
            Rect::new(1, 3, 138, 35)
        );
        assert!(nav.tree.area.is_empty());
    }
}
