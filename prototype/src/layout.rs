//! Shared panel geometry and preferences, in terminal cells.
mod dock;
use crate::{ui, workspace};
use crossterm::event::{Event, KeyCode, KeyEventKind, MouseButton::Left, MouseEventKind as Mouse};
pub use dock::{Action, zoom_width};
use ratatui::{Frame, layout::Rect, style::Modifier};
use serde_json_lenient::{Value, json};
use std::{io, path::PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Divider {
    Tree,
    Height,
    Output,
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Ratios {
    tree: u32,
    bottom: u32,
    output: u32,
}

const SCALE: u32 = 10000;
impl Default for Ratios {
    fn default() -> Self {
        Self {
            tree: 2300,
            bottom: 2500,
            output: 5000,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Sizes {
    pub tree: u16,
    pub bottom: u16,
    pub output: u16,
    pub tree_right: bool,
    pub shell_left: bool,
}

impl Ratios {
    fn read(data: &Value) -> Self {
        let mut saved = Self::default();
        for (key, slot) in [
            ("tree", &mut saved.tree),
            ("bottom", &mut saved.bottom),
            ("output", &mut saved.output),
        ] {
            if let Some(n) = data[key]
                .as_u64()
                .filter(|n| (1..u64::from(SCALE)).contains(n))
            {
                *slot = n as u32;
            }
        }
        saved
    }

    fn sizes(self, (w, h): (u16, u16), visible: bool) -> Sizes {
        let scale = |length: u16, ratio| (u32::from(length) * ratio / SCALE) as u16;
        let mut sizes = Sizes::default();
        if w >= crate::tree::DOCK_WIDTH {
            sizes.tree = scale(w, self.tree).clamp(24, w - crate::tree::MIN_EDITOR);
            sizes.output = scale(w, self.output).clamp(36, w - 32);
        }
        if visible && h >= 5 {
            sizes.bottom = if h >= 24 {
                scale(h, self.bottom).clamp(6, h - 12)
            } else {
                (h / 4).max(3)
            };
        }
        sizes
    }
}

#[derive(Clone, Copy)]
struct Drag {
    divider: Divider,
    start: (u16, u16),
    original: Ratios,
    sizes: Sizes,
}

#[derive(Default)]
pub struct Panels {
    dock: dock::Dock,
    buttons: Vec<(Rect, crate::bars::Hit)>,
    ratios: Ratios,
    path: Option<PathBuf>,
    size: (u16, u16),
    handles: Vec<(Divider, Rect)>,
    hover: Option<Divider>,
    drag: Option<Drag>,
    cancelled: bool,
}

impl Panels {
    pub fn load() -> Self {
        let path = workspace::state_root().map(|p| p.join("layout.json"));
        let data = workspace::read_state(path.as_deref());
        Self {
            ratios: Ratios::read(&data),
            dock: dock::Dock::read(&data),
            path,
            ..Self::default()
        }
    }

    pub fn sizes(&self, size: (u16, u16), visible: bool) -> Sizes {
        // The backend can resize before the corresponding input event arrives.
        if let Some(drag) = self.drag
            && self.size != size
        {
            return drag.original.sizes(size, visible);
        }
        self.ratios.sizes(size, visible)
    }

    fn save(&self, warning: &mut Option<String>) {
        let r = self.ratios;
        let data = json!({"tree":r.tree, "bottom":r.bottom, "output":r.output,
            "treeRight": self.dock.tree_right, "terminalLeft": self.dock.shell_left,
            "autoTree": self.dock.auto_tree, "autoBottom": self.dock.auto_bottom});
        let result = self
            .path
            .as_deref()
            .ok_or_else(|| io::Error::other("sin carpeta de preferencias"))
            .and_then(|path| workspace::save(path, &data));
        if let Err(e) = result {
            *warning = Some(format!("Distribución aplicada solo en esta sesión · {e}"));
        }
    }

    fn cancel(&mut self) {
        if let Some(drag) = self.drag.take() {
            self.ratios = drag.original;
            self.cancelled = true;
        }
        self.hover = None;
    }

    fn adjust(&mut self, drag: Drag, x: u16, y: u16) {
        let (w, h) = self.size;
        let delta = |start: u16, end: u16| i32::from(end) - i32::from(start);
        let dx = delta(drag.start.0, x);
        let dy = delta(drag.start.1, y);
        // Round up here so flooring the scaled size restores the exact cell.
        let ratio = |cells: u16, change: i32, min: u16, max: u16, total: u16, previous| {
            let next = (i32::from(cells) + change).clamp(min.into(), max.into()) as u32;
            if next == u32::from(cells) {
                previous
            } else {
                (next * SCALE).div_ceil(total.into())
            }
        };
        let s = drag.sizes;
        let old = drag.original;
        match drag.divider {
            Divider::Tree => {
                let dx = if self.dock.tree_right { -dx } else { dx };
                self.ratios.tree = ratio(s.tree, dx, 24, w - crate::tree::MIN_EDITOR, w, old.tree)
            }
            Divider::Height => self.ratios.bottom = ratio(s.bottom, -dy, 6, h - 12, h, old.bottom),
            Divider::Output => {
                let dx = if self.dock.shell_left { -dx } else { dx };
                self.ratios.output = ratio(s.output, dx, 36, w - 32, w, old.output)
            }
        }
    }

    pub fn highlight(&self) -> Option<Divider> {
        self.drag.map(|d| d.divider).or(self.hover)
    }

    pub fn handle(&mut self, event: &Event, warning: &mut Option<String>) -> bool {
        if matches!(event, Event::FocusLost | Event::Resize(..)) {
            self.cancel();
            return false;
        }
        if self.drag.is_some()
            && matches!(event, Event::Key(k) if k.code == KeyCode::Esc && k.kind != KeyEventKind::Release)
        {
            self.cancel();
            return true;
        }
        let Event::Mouse(m) = event else {
            return self.drag.is_some();
        };
        let point = (m.column, m.row);
        let over = self
            .handles
            .iter()
            .find(|(_, r)| r.contains(point.into()))
            .map(|(d, _)| *d);
        if m.kind == Mouse::Down(Left) {
            self.cancel();
            self.cancelled = false;
            if let Some(divider) = over {
                self.drag = Some(Drag {
                    divider,
                    start: point,
                    original: self.ratios,
                    sizes: self.sizes(self.size, true),
                });
                return true;
            }
        }
        if self.cancelled && matches!(m.kind, Mouse::Drag(Left) | Mouse::Up(Left)) {
            self.cancelled = m.kind != Mouse::Up(Left);
            return true;
        }
        if let Some(drag) = self.drag {
            if matches!(m.kind, Mouse::Drag(Left) | Mouse::Up(Left)) {
                self.adjust(drag, m.column, m.row);
                if m.kind == Mouse::Up(Left) {
                    self.drag = None;
                    if drag.original != self.ratios {
                        self.save(warning);
                    }
                }
            }
            return true;
        }
        if m.kind == Mouse::Moved {
            self.hover = over;
        }
        false
    }

    pub fn render(&mut self, f: &mut Frame, tree: Rect, terminal: Rect, sizes: Sizes, modal: bool) {
        let area = f.area();
        let (w, h) = (area.width, area.height);
        self.handles.clear();
        if (w, h) != self.size || modal {
            self.cancel();
        }
        self.size = (w, h);
        if modal || !ui::framed(w, h) {
            return;
        }
        let bottom = h - 1 - sizes.bottom;
        let gap = if w >= 120 { 3 } else { 2 };
        if !tree.is_empty() && w > crate::tree::DOCK_WIDTH {
            self.handles.push((
                Divider::Tree,
                Rect::new(
                    if sizes.tree_right {
                        tree.x - gap
                    } else {
                        tree.right()
                    },
                    tree.y,
                    gap,
                    tree.height,
                ),
            ));
        }
        let split = !terminal.is_empty() && terminal.width < w;
        if sizes.bottom > 0 {
            let rows = if split { 2 } else { 1 };
            self.handles
                .push((Divider::Height, Rect::new(0, bottom - 1, w, rows)));
        }
        if split {
            self.handles.push((
                Divider::Output,
                Rect::new(
                    if sizes.shell_left {
                        terminal.right()
                    } else {
                        terminal.x - gap
                    },
                    terminal.y,
                    gap,
                    terminal.height,
                ),
            ));
        }
        let active = self.highlight();
        for &(divider, rect) in &self.handles {
            if active == Some(divider) {
                let style = if self.drag.is_some() {
                    ui::theme().pressed
                } else {
                    ui::theme().hover
                };
                f.buffer_mut()
                    .set_style(rect, style.add_modifier(Modifier::BOLD));
                let symbol = if divider == Divider::Height {
                    "↕"
                } else {
                    "↔"
                };
                f.render_widget(
                    symbol,
                    Rect::new(rect.x + rect.width / 2, rect.y + rect.height / 2, 1, 1),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyModifiers, MouseEvent};
    use ratatui::{Terminal, backend::TestBackend};

    fn mouse(kind: Mouse, column: u16, row: u16) -> Event {
        Event::Mouse(MouseEvent {
            kind,
            column,
            row,
            modifiers: KeyModifiers::NONE,
        })
    }

    #[test]
    fn malformed_or_extreme_preferences_keep_panes_usable() {
        assert_eq!(
            Ratios::read(&json!({"tree":0,"bottom":"bad","output":10000})),
            Ratios::default()
        );
        let r = Ratios::read(&json!({"tree":9999,"bottom":9999,"output":1}));
        for width in 100..=200 {
            let size = r.sizes((width, 40), true);
            assert_eq!(width - size.tree, crate::tree::MIN_EDITOR);
            assert_eq!(size.bottom, 28);
            assert_eq!(size.output, 36);
        }
        assert_eq!(r.sizes((80, 12), true).bottom, 3);
        assert_eq!(r.sizes((80, 40), false).bottom, 0);
    }

    #[test]
    fn borders_do_not_capture_content_or_modal_clicks() {
        let mut panels = Panels::default();
        let mut term = Terminal::new(TestBackend::new(140, 40)).unwrap();
        let sizes = panels.sizes((140, 40), true);
        for modal in [false, true] {
            term.draw(|f| {
                panels.render(
                    f,
                    Rect::new(1, 2, 29, 26),
                    Rect::new(71, 30, 68, 8),
                    sizes,
                    modal,
                )
            })
            .unwrap();
            for (x, y, expected) in [
                (29, 4, false),
                (30, 4, true),
                (32, 4, true),
                (33, 4, false),
                (48, 28, true),
                (48, 29, true),
                (67, 31, false),
                (68, 31, true),
                (70, 31, true),
                (71, 31, false),
            ] {
                assert_eq!(
                    panels.handle(&mouse(Mouse::Down(Left), x, y), &mut None),
                    expected && !modal
                );
                panels.handle(&mouse(Mouse::Up(Left), x, y), &mut None);
            }
        }
    }

    #[test]
    fn losing_focus_cancels_drag_and_consumes_release() {
        let mut panels = Panels {
            size: (140, 40),
            handles: vec![(Divider::Tree, Rect::new(30, 2, 3, 26))],
            ..Default::default()
        };
        let mut warning = None;
        assert!(panels.handle(&mouse(Mouse::Down(Left), 32, 6), &mut warning));
        assert!(panels.handle(&mouse(Mouse::Drag(Left), 56, 6), &mut warning));
        assert_eq!(panels.sizes((140, 40), true).tree, 56);
        panels.handle(&Event::FocusLost, &mut warning);
        assert!(panels.handle(&mouse(Mouse::Up(Left), 56, 6), &mut warning));
        assert_eq!(panels.ratios, Ratios::default());
        assert!(warning.is_none());
    }
}
