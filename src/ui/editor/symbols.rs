use crate::i18n::tr;
use crate::{ui, ui::bars::Hit};
use crossterm::event::{
    Event, KeyCode as Key, KeyEventKind, KeyModifiers, MouseEventKind as Mouse,
};
use ratatui::{
    Frame,
    layout::Rect,
    widgets::{Clear, Paragraph},
};
use rmpv::Value;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Types,
    Members,
    Select(usize),
}

struct Symbol {
    kind: String,
    name: String,
    start: u64,
    end: u64,
    owner: usize,
    jump: u64,
}

impl Symbol {
    fn parse(v: &Value) -> Option<Self> {
        Some(Self {
            kind: v[0].as_str()?.into(),
            name: v[1].as_str()?.replace(char::is_control, " "),
            start: v[2].as_u64()?,
            end: v[3].as_u64()?,
            owner: v[4].as_u64()? as usize,
            jump: v[5].as_u64()?,
        })
    }
    fn is_type(&self) -> bool {
        matches!(
            self.kind.as_str(),
            "Clase" | "Interfaz" | "Estructura" | "Registro" | "Enum"
        )
    }
}

#[derive(Default)]
pub struct Symbols {
    pub version: u64,
    server: bool,
    buf: u64,
    tick: u64,
    entries: Vec<Symbol>,
    pub line: u64,
    page: Option<Action>,
    query: String,
    selected: usize,
    controls: Vec<(Rect, Hit)>,
}

impl Symbols {
    pub fn update(&mut self, data: &Value) {
        self.version += 1;
        self.server = data[4].as_bool().unwrap_or(false);
        let buf = data[0].as_u64().unwrap_or_default();
        let tick = data[1].as_u64().unwrap_or_default();
        if buf != self.buf || tick != self.tick {
            self.page = None;
        }
        self.buf = buf;
        self.tick = tick;
        self.entries = data[2]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Symbol::parse)
            .collect();
        self.line = data[3].as_u64().unwrap_or(1);
        if self.entries.is_empty() {
            self.page = None;
        }
    }
    pub fn available(&self) -> bool {
        !self.entries.is_empty()
    }
    pub fn source(&self) -> &'static str {
        if self.server { "Roslyn" } else { "Local" }
    }
    pub fn choices(&self) -> Vec<crate::ui::editor::navigation::Choice> {
        self.entries
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let owner = s.owner.checked_sub(1).and_then(|idx| self.entries.get(idx));
                let name =
                    owner.map_or_else(|| s.name.clone(), |t| format!("{}.{}", t.name, s.name));
                crate::ui::editor::navigation::Choice {
                    name,
                    detail: format!("{} · L{}", tr(&s.kind), s.jump),
                    action: Hit::Symbols(Action::Select(i)),
                    enabled: true,
                }
            })
            .collect()
    }
    pub fn open(&self) -> bool {
        self.page.is_some()
    }
    pub fn controls(&self) -> impl Iterator<Item = (Rect, Hit)> + '_ {
        self.controls.iter().copied()
    }

    fn active(&self, types: bool) -> Option<usize> {
        self.entries
            .iter()
            .enumerate()
            .filter(|(_, s)| s.is_type() == types && (s.start..=s.end).contains(&self.line))
            .min_by_key(|(_, s)| s.end - s.start)
            .map(|(i, _)| i)
    }

    fn rows(&self) -> Vec<usize> {
        let types = self.page == Some(Action::Types);
        let owner = self.active(true).map(|i| i + 1);
        let needle = self.query.to_lowercase();
        self.entries
            .iter()
            .enumerate()
            .filter(|(_, s)| {
                s.is_type() == types
                    && (types || s.owner == 0 || owner.is_none_or(|i| i == s.owner))
                    && (needle.is_empty() || s.name.to_lowercase().contains(&needle))
            })
            .map(|(i, _)| i)
            .collect()
    }

    pub fn handle(
        &mut self,
        event: &Event,
        hit: Option<Hit>,
        warning: &mut Option<String>,
    ) -> Option<Vec<Value>> {
        let mut action = match hit {
            Some(Hit::Symbols(a)) => Some(a),
            _ => None,
        };
        if action.is_none() {
            let key = match event {
                Event::Key(k) if k.kind != KeyEventKind::Release => k.code,
                Event::Mouse(m) if m.kind == Mouse::ScrollUp => Key::Up,
                Event::Mouse(m) if m.kind == Mouse::ScrollDown => Key::Down,
                Event::Mouse(m) if matches!(m.kind, Mouse::Down(_)) => Key::Esc,
                _ => return None,
            };
            match key {
                Key::Esc => self.page = None,
                Key::Char(c @ ('c' | 'n')) if matches!(event,Event::Key(k) if k.modifiers==KeyModifiers::ALT) =>
                {
                    action = Some(if c == 'c' {
                        Action::Types
                    } else {
                        Action::Members
                    });
                }
                Key::Tab | Key::BackTab => {
                    action = Some(if self.page == Some(Action::Types) {
                        Action::Members
                    } else {
                        Action::Types
                    })
                }
                Key::Up => self.selected = self.selected.saturating_sub(1),
                Key::Down => {
                    self.selected = (self.selected + 1).min(self.rows().len().saturating_sub(1))
                }
                Key::Home => self.selected = 0,
                Key::End => self.selected = self.rows().len().saturating_sub(1),
                Key::Backspace => {
                    self.query.pop();
                    self.selected = 0;
                }
                Key::Char(c) if !c.is_control() && self.query.len() < 128 => {
                    self.query.push(c);
                    self.selected = 0;
                }
                Key::Enter => action = self.rows().get(self.selected).copied().map(Action::Select),
                _ => {}
            }
        }
        match action? {
            Action::Select(i) => {
                let line = self.entries.get(i)?.jump;
                self.page = None;
                return Some(vec![self.buf.into(), self.tick.into(), line.into()]);
            }
            page => {
                if self.entries.is_empty() {
                    *warning = Some(tr("No hay símbolos disponibles en este documento").into());
                    return None;
                }
                *warning = None;
                self.page = Some(page);
                self.query.clear();
                let current = self.active(page == Action::Types);
                self.selected = self
                    .rows()
                    .iter()
                    .position(|i| Some(*i) == current)
                    .unwrap_or(0);
            }
        }
        None
    }

    // Keep the tab strip and its hit boxes fixed. Only the Neovim grid moves.
    pub fn bar(&mut self, f: &mut Frame, mut area: Rect, visible: bool) -> Rect {
        self.controls.clear();
        if !visible || self.entries.is_empty() || area.height < 6 || area.width < 34 {
            return area;
        }
        let left = area.width / 2;
        for (action, rect, empty) in [
            (
                Action::Types,
                Rect::new(area.x, area.y, left, 1),
                tr("Tipos"),
            ),
            (
                Action::Members,
                Rect::new(area.x + left, area.y, area.width - left, 1),
                tr("Miembros"),
            ),
        ] {
            let types = action == Action::Types;
            let label = self.active(types).map_or_else(
                || empty.to_owned(),
                |i| {
                    let s = &self.entries[i];
                    format!("{}  {}", tr(&s.kind), s.name)
                },
            );
            let space = usize::from(rect.width) - 4;
            let label = ui::middle(&label, space);
            let style = if self.page == Some(action) {
                ui::theme().selected
            } else {
                ui::theme().bar
            };
            f.render_widget(
                Paragraph::new(format!(" {label:<space$} ▾ ")).style(style),
                rect,
            );
            self.controls.push((rect, Hit::Symbols(action)));
        }
        area.y += 1;
        area.height -= 1;
        area
    }

    pub fn popup(&mut self, f: &mut Frame, grid: Rect) {
        let Some(page) = self.page else {
            return;
        };
        let area = f.area();
        let rows = self.rows();
        self.selected = self.selected.min(rows.len().saturating_sub(1));
        let types = page == Action::Types;
        let width = grid.width.div_ceil(2).clamp(42, 72).min(area.width);
        let x = if types {
            grid.x
        } else {
            grid.right().saturating_sub(width)
        }
        .min(area.width - width);
        let height = (rows.len().clamp(1, 10) as u16 + 3).min(area.height.saturating_sub(1));
        if height < 4 {
            return;
        }
        let y = grid.y.min(area.height - 1 - height);
        let rect = Rect::new(x, y, width, height);
        let block = ui::popup(if types {
            tr(" Tipos · Alt+C ")
        } else {
            tr(" Miembros · Alt+N ")
        })
        .title_bottom(tr(" Tab Cambiar · Enter Ir · Esc Cerrar "));
        let inner = block.inner(rect);
        f.render_widget(Clear, rect);
        f.render_widget(block, rect);
        let row = |i| Rect::new(inner.x, inner.y + i, inner.width, 1);
        f.render_widget(
            Paragraph::new(ui::input_line(tr(" Buscar "), &self.query, inner.width))
                .style(ui::theme().bar),
            row(0),
        );
        let count = usize::from(inner.height - 1);
        let first = (self.selected + 1).saturating_sub(count);
        if rows.is_empty() {
            f.render_widget(
                Paragraph::new(tr(" Sin coincidencias")).style(ui::theme().secondary),
                row(1),
            );
        }
        for (n, &i) in rows.iter().skip(first).take(count).enumerate() {
            let s = &self.entries[i];
            let suffix = format!("Ln {}", s.jump);
            let room = usize::from(inner.width).saturating_sub(suffix.len() + 4);
            let label = ui::middle(&format!("{}  {}", tr(&s.kind), s.name), room);
            let rect = row(n as u16 + 1);
            ui::row(
                f,
                rect,
                &format!("{label:<room$} {suffix}"),
                ui::theme().panel,
                first + n == self.selected,
            );
            self.controls.push((rect, Hit::Symbols(Action::Select(i))));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(kind: &str, name: &str, start: u64, end: u64, owner: usize) -> Symbol {
        Symbol {
            kind: kind.into(),
            name: name.into(),
            start,
            end,
            owner,
            jump: start,
        }
    }

    #[test]
    fn innermost_type_limits_members_and_search() {
        let mut symbols = Symbols {
            line: 6,
            page: Some(Action::Members),
            entries: vec![
                entry("Clase", "Outer", 1, 20, 0),
                entry("Clase", "Inner", 4, 10, 0),
                entry("Método", "Save", 5, 9, 2),
                entry("Propiedad", "Name", 12, 12, 1),
            ],
            ..Default::default()
        };
        assert_eq!(symbols.active(true), Some(1));
        assert_eq!(symbols.active(false), Some(2));
        assert_eq!(symbols.rows(), vec![2]);
        symbols.line = 12;
        assert_eq!(symbols.rows(), vec![3]);
        symbols.line = 21;
        assert_eq!(symbols.rows(), vec![2, 3]);
        symbols.query = "SaV".into();
        assert_eq!(symbols.rows(), vec![2]);
    }

    #[test]
    fn compact_bar_preserves_grid_space() {
        use ratatui::{Terminal, backend::TestBackend};
        let mut symbols = Symbols {
            entries: vec![entry("Clase", "Example", 1, 3, 0)],
            ..Default::default()
        };
        let mut term = Terminal::new(TestBackend::new(52, 12)).unwrap();
        term.draw(|f| {
            let editor = Rect::new(0, 2, 52, 8);
            assert_eq!(symbols.bar(f, editor, true), Rect::new(0, 3, 52, 7));
            assert_eq!(symbols.controls().count(), 2);
            assert_eq!(symbols.bar(f, editor, false), editor);
            assert_eq!(symbols.controls().count(), 0);
        })
        .unwrap();
    }
}
