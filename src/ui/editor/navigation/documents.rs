use super::{Button, Effect, Event, Key, Mouse, MouseButton, Navigation, Tab, file, label, ui};
use crate::i18n::tr;
use ratatui::{
    Frame,
    layout::Rect,
    text::{Line, Span},
    widgets::{Block, Clear, Paragraph},
};
use std::collections::HashMap;
use unicode_width::UnicodeWidthStr;

// Resolve equal names only when Neovim publishes a new buffer list.
pub(super) fn titles(tabs: &mut [Tab]) {
    let mut counts = HashMap::new();
    for tab in tabs.iter() {
        let mut suffix = String::new();
        for part in tab.path.iter().rev() {
            if !suffix.is_empty() {
                suffix.insert(0, '/');
            }
            suffix.insert_str(0, &part.to_string_lossy());
            *counts.entry(suffix.clone()).or_insert(0usize) += 1;
        }
    }
    for tab in tabs {
        let mut suffix = String::new();
        for part in tab.path.iter().rev() {
            if !suffix.is_empty() {
                suffix.insert(0, '/');
            }
            suffix.insert_str(0, &part.to_string_lossy());
            if counts[&suffix] == 1 {
                break;
            }
        }
        tab.title = if suffix.is_empty() {
            tr("Sin nombre").into()
        } else {
            label(&suffix)
        };
    }
}

#[derive(Default)]
pub(super) struct OpenList {
    pub(super) index: usize,
    bounds: Rect,
    offset: usize,
}
impl OpenList {
    pub(super) fn at(index: usize) -> Self {
        Self {
            index,
            ..Self::default()
        }
    }
    pub(super) fn new(tabs: &[Tab]) -> Self {
        Self {
            index: tabs.iter().position(|t| t.active).unwrap_or(0),
            ..Self::default()
        }
    }
}

pub(super) fn language(filetype: &str) -> String {
    let name = match filetype {
        "" | "text" => return String::new(),
        "cs" => "C#",
        "fsharp" => "F#",
        "javascript" => "JS",
        "typescript" => "TS",
        "javascriptreact" => "JSX",
        "typescriptreact" => "TSX",
        "markdown" => "MD",
        "cpp" => "C++",
        other => return format!(" [{}]", ui::middle(&label(other).to_uppercase(), 8)),
    };
    format!(" [{name}]")
}

impl Tab {
    fn width(&self) -> usize {
        self.title.width().min(30)
            + 5
            + if self.active {
                self.language.width()
            } else {
                0
            }
            + usize::from(self.pinned) * 2
            + usize::from(self.modified) * 2
            + usize::from(self.conflict) * 11
    }
}

impl Navigation {
    pub(super) fn move_tab(&mut self, from: u64, to: u64) {
        let Some(i) = self.tabs.iter().position(|t| t.id == from) else {
            return;
        };
        let Some(j) = self.tabs.iter().position(|t| t.id == to) else {
            return;
        };
        if self.tabs[i].pinned != self.tabs[j].pinned {
            self.warning = Some(tr("Las pestañas fijadas van primero").into());
            return;
        }
        let tab = self.tabs.remove(i);
        self.tabs.insert(j, tab);
        if let Some(list) = &mut self.documents {
            list.index = j;
        }
    }

    pub(super) fn pin_tab(&mut self, id: u64) {
        let Some(i) = self.tabs.iter().position(|t| t.id == id) else {
            return;
        };
        let mut tab = self.tabs.remove(i);
        tab.pinned = !tab.pinned;
        let j = self.tabs.partition_point(|t| t.pinned);
        self.tabs.insert(j, tab);
        if let Some(list) = &mut self.documents {
            list.index = j;
        }
    }

    pub(super) fn close_group(&mut self, action: Button) -> Effect {
        let keep = match action {
            Button::CloseOthers(id) if self.tabs.iter().any(|t| t.id == id) => Some(id),
            Button::CloseSaved => None,
            _ => return Effect::Draw,
        };
        let ids: Vec<_> = self
            .tabs
            .iter()
            .filter(|t| t.in_group && Some(t.id) != keep && !t.pinned && !t.modified && !t.conflict)
            .map(|t| t.id.into())
            .collect();
        self.documents = None;
        if ids.is_empty() {
            self.warning = Some(tr("No hay pestañas guardadas sin fijar para cerrar").into());
            return Effect::Draw;
        }
        file("close_group", rmpv::Value::Array(ids), 0, 0)
    }

    pub(super) fn render_tabs(&mut self, f: &mut Frame, focused: bool) {
        let width = self.editor.width as usize;
        let y = self.editor.y - 1;
        f.render_widget(
            Block::default().style(ui::theme().panel),
            Rect::new(self.editor.x, y, self.editor.width, 1),
        );
        let tabs: Vec<_> = self.tabs.iter().filter(|t| t.in_group).collect();
        if tabs.is_empty() || width == 0 {
            return;
        }
        let active = tabs.iter().position(|t| t.active).unwrap_or(0);
        let total = tabs.len();
        let overflow = tabs.iter().map(|t| t.width()).sum::<usize>() > width && total > 1;
        let reserve = if overflow {
            format!(" +{} ", total - 1)
                .len()
                .min(width.saturating_sub(6))
        } else {
            0
        };
        let available = width - reserve;
        let mut visible = vec![false; total];
        visible[active] = true;
        let mut remaining = available.saturating_sub(tabs[active].width());
        let pinned = tabs.partition_point(|t| t.pinned);
        for i in (0..pinned)
            .chain((pinned..active).rev())
            .chain(active + 1..total)
        {
            if !visible[i] && tabs[i].width() <= remaining {
                visible[i] = true;
                remaining -= tabs[i].width();
            }
        }
        let hidden = visible.iter().filter(|v| !**v).count();
        let mut x = self.editor.x;
        for (tab, shown) in tabs.iter().zip(visible) {
            if !shown {
                continue;
            }
            let slot = tab.width().min(available);
            let (mark, style) = ui::tab(tab.active, focused);
            let close = if slot >= 6 { 3 } else { 0 };
            let compare = if !tab.conflict {
                0
            } else if slot >= 21 {
                11
            } else if slot >= 10 {
                3
            } else {
                0
            };
            let body = slot - close - compare;
            let prefix = format!(
                "{} {}{}",
                mark,
                if tab.pinned { "◆ " } else { "" },
                if tab.modified { "* " } else { "" }
            );
            let space = body.saturating_sub(prefix.width());
            // Preserve the filename and close/compare actions on narrow terminals.
            let badge = if tab.active && space >= tab.language.width() + tab.title.width().min(10) {
                tab.language.as_str()
            } else {
                ""
            };
            let title = ui::middle(&tab.title, space.saturating_sub(badge.width()));
            let text = Line::from(vec![
                Span::raw(format!("{prefix}{title}")),
                Span::styled(badge, ui::theme().run),
            ]);
            let rect = Rect::new(x, y, body as u16, 1);
            self.buttons.push((rect, Button::Select(tab.id)));
            f.render_widget(Paragraph::new(text).style(style), rect);
            x = rect.right();
            if compare > 0 {
                let rect = Rect::new(x, y, compare as u16, 1);
                self.buttons.push((rect, Button::Compare(tab.id)));
                f.render_widget(
                    Paragraph::new(if compare == 11 {
                        tr(" ! Comparar")
                    } else {
                        " ! "
                    })
                    .style(ui::theme().conflict),
                    rect,
                );
                x = rect.right();
            }
            if close > 0 {
                let rect = Rect::new(x, y, 3, 1);
                self.buttons.push((rect, Button::Close(tab.id)));
                f.render_widget(Paragraph::new(" × ").style(style), rect);
                x = rect.right();
            }
        }
        if reserve > 0 {
            let rect = Rect::new(self.editor.x + available as u16, y, reserve as u16, 1);
            self.buttons.push((rect, Button::Documents));
            f.render_widget(
                Paragraph::new(format!("+{hidden}"))
                    .centered()
                    .style(ui::theme().accent),
                rect,
            );
        }
    }

    pub(super) fn document_input(
        &mut self,
        key: Option<Key>,
        event: &Event,
        tasks: &mut super::Tasks,
    ) -> Effect {
        // Modified shortcuts must never trigger a single-letter close action.
        if let Event::Key(k) = event
            && matches!(k.code, Key::Char(_))
            && (!k.modifiers.is_empty() || k.kind != super::KeyEventKind::Press)
        {
            return Effect::Draw;
        }
        let list = self.documents.as_mut().unwrap();
        let last = self.tabs.len().saturating_sub(1);
        let i = list.index.min(last);
        let Some(tab) = self.tabs.get(i) else {
            return Effect::Draw;
        };
        let id = tab.id;
        match (key, event) {
            (Some(Key::Char('p')), _) => return self.button(Button::Pin(id), tasks),
            (Some(Key::Char('o')), _) => return self.button(Button::CloseOthers(id), tasks),
            (Some(Key::Char('a')), _) => return self.button(Button::CloseSaved, tasks),
            (Some(Key::Char('x')), _) => return self.button(Button::Close(id), tasks),
            (Some(Key::Left), _) if i > 0 => {
                return self.button(Button::Move(id, self.tabs[i - 1].id), tasks);
            }
            (Some(Key::Right), _) if i < last => {
                return self.button(Button::Move(id, self.tabs[i + 1].id), tasks);
            }
            (Some(Key::Enter), _) => return self.button(Button::Select(id), tasks),
            (Some(Key::Esc), _) => self.documents = None,
            (Some(Key::Up | Key::Char('k')), _) => list.index = i.saturating_sub(1),
            (Some(Key::Down | Key::Char('j')), _) => list.index = (i + 1).min(last),
            (Some(Key::Home), _) => list.index = 0,
            (Some(Key::End), _) => list.index = last,
            (_, Event::Mouse(m)) => match m.kind {
                Mouse::ScrollUp => list.index = i.saturating_sub(3),
                Mouse::ScrollDown => list.index = (i + 3).min(last),
                Mouse::Down(MouseButton::Left) => self.documents = None,
                _ => {}
            },
            _ => {}
        }
        Effect::Draw
    }

    pub(super) fn render_documents(&mut self, f: &mut Frame) {
        let Some(list) = self.documents.as_mut() else {
            return;
        };
        self.buttons.clear();
        let area = f.area();
        let h = area
            .height
            .saturating_sub(1)
            .min(18)
            .min((self.tabs.len() + 3) as u16);
        let w = area.width.min(88);
        let rect = Rect::new((area.width - w) / 2, (area.height - h) / 2, w, h);
        let title = tr_format!(
            " Documentos abiertos ({}) ",
            " Open documents ({}) ",
            self.tabs.len()
        );
        let block = ui::popup(&title).title_bottom(tr(" ← → mover · Enter abrir · Esc cerrar "));
        list.bounds = block.inner(rect);
        f.render_widget(Clear, rect);
        f.render_widget(block, rect);
        list.index = list.index.min(self.tabs.len().saturating_sub(1));
        if list.bounds.height >= 2
            && let Some(tab) = self.tabs.get(list.index)
        {
            list.bounds.height -= 1;
            let mut x = list.bounds.x;
            let compact = list.bounds.width < 56;
            for (caption, action) in [
                (
                    if tab.pinned {
                        tr(" p Soltar ")
                    } else {
                        tr(" p Fijar ")
                    },
                    Button::Pin(tab.id),
                ),
                (tr(" x Cerrar "), Button::Close(tab.id)),
                (
                    if compact {
                        tr(" o Otras ")
                    } else {
                        tr(" o Cerrar otras ")
                    },
                    Button::CloseOthers(tab.id),
                ),
                (
                    if compact {
                        tr(" a Guardadas ")
                    } else {
                        tr(" a Cerrar guardadas ")
                    },
                    Button::CloseSaved,
                ),
            ] {
                let width = caption.width() as u16;
                if x + width > list.bounds.right() {
                    break;
                }
                let r = Rect::new(x, list.bounds.bottom(), width, 1);
                f.render_widget(Paragraph::new(caption).style(ui::theme().bar), r);
                self.buttons.push((r, action));
                x += width;
            }
        }
        let count = list.bounds.height as usize;
        list.offset = list
            .offset
            .min(list.index)
            .max((list.index + 1).saturating_sub(count));
        for (i, tab) in self.tabs.iter().enumerate().skip(list.offset).take(count) {
            let row = Rect::new(
                list.bounds.x,
                list.bounds.y + (i - list.offset) as u16,
                list.bounds.width,
                1,
            );
            self.buttons.push((row, Button::Select(tab.id)));
            let text = format!(
                "{}{}{}{} {}",
                if tab.active {
                    "•"
                } else if !tab.in_group {
                    "↗"
                } else {
                    " "
                },
                if tab.modified { "*" } else { " " },
                if tab.conflict { "!" } else { " " },
                if tab.pinned { "◆" } else { " " },
                ui::middle(&tab.title, row.width.saturating_sub(7) as usize)
            );
            ui::row(
                f,
                row,
                &text,
                if tab.conflict {
                    ui::theme().warning
                } else if tab.active {
                    ui::theme().current
                } else {
                    ui::theme().panel
                },
                i == list.index,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inactive_editor_preserves_tab_width_and_actions() {
        let temp = tempfile::tempdir().unwrap();
        let (tx, _) = std::sync::mpsc::sync_channel(1);
        let mut nav = Navigation::new(temp.path().to_owned(), tx);
        nav.tabs.push(Tab {
            id: 1,
            title: "Prueba-archivo-largo.cs".into(),
            language: language("cs"),
            path: "Prueba-archivo-largo.cs".into(),
            active: true,
            pinned: false,
            in_group: true,
            modified: true,
            conflict: true,
        });
        for width in [18, 26, 52, 80, 100, 140] {
            let mut t =
                ratatui::Terminal::new(ratatui::backend::TestBackend::new(width, 3)).unwrap();
            nav.layout(
                (width, 24),
                crate::ui::layout::Panels::default().sizes((width, 24), true),
            );
            let mut previous = None;
            for focused in [true, false, true] {
                t.draw(|f| nav.render_tabs(f, focused)).unwrap();
                let buf = t.backend().buffer();
                let row: String = buf
                    .content
                    .iter()
                    .skip((width * (nav.editor.y - 1) + nav.editor.x) as usize)
                    .take(nav.editor.width as usize)
                    .map(|c| c.symbol())
                    .collect();
                assert!(row.starts_with(if focused { "> * " } else { "• * " }));
                assert!(row.contains('!') && row.contains('×'));
                assert_eq!(row.contains("[C#]"), width >= 52);
                assert_eq!(
                    buf[(nav.editor.x, nav.editor.y - 1)]
                        .modifier
                        .contains(ratatui::style::Modifier::UNDERLINED),
                    focused
                );
                let rest = row.chars().skip(1).collect::<String>();
                assert_eq!(previous.get_or_insert(rest.clone()), &rest);
            }
        }
    }
    #[test]
    fn batch_close_excludes_pinned_dirty_and_conflicted_buffers() {
        let temp = tempfile::tempdir().unwrap();
        let (tx, _) = std::sync::mpsc::sync_channel(1);
        let mut nav = Navigation::new(temp.path().to_owned(), tx);
        let buffers = rmpv::Value::Array(
            (1..=6_u64)
                .map(|id| {
                    rmpv::Value::Array(vec![
                        id.into(),
                        format!("{id}.txt").into(),
                        (id == 2).into(),
                        (id == 3).into(),
                        (id == 4).into(),
                    ])
                })
                .collect(),
        );
        nav.tabs(&buffers);
        nav.pin_tab(5);
        nav.move_tab(6, 1);
        nav.tabs(&buffers);
        assert_eq!(
            nav.tabs.iter().map(|t| t.id).collect::<Vec<_>>(),
            [5, 6, 1, 2, 3, 4]
        );
        nav.move_tab(1, 5);
        assert!(nav.tabs[0].pinned);
        for (action, expected) in [
            (Button::CloseOthers(1), vec![6_u64, 3]),
            (Button::CloseSaved, vec![6, 1, 3]),
        ] {
            let Effect::Lua(_, _, args) = nav.close_group(action) else {
                panic!("missing close request")
            };
            assert_eq!(
                args[1],
                rmpv::Value::Array(expected.into_iter().map(Into::into).collect())
            );
        }
        assert!(matches!(
            nav.close_group(Button::CloseOthers(99)),
            Effect::Draw
        ));
    }

    #[test]
    fn shortest_unique_path_suffixes() {
        let mut tabs = [
            "A/src/Program.cs",
            "B/src/Program.cs",
            "Worker/Program.cs",
            "A/src/Unique.cs",
            "",
        ]
        .map(|p| Tab {
            id: 1,
            path: p.into(),
            title: String::new(),
            language: language("cs"),
            active: false,
            pinned: false,
            in_group: true,
            modified: false,
            conflict: false,
        });
        titles(&mut tabs);
        assert_eq!(
            tabs.map(|t| t.title),
            [
                "A/src/Program.cs",
                "B/src/Program.cs",
                "Worker/Program.cs",
                "Unique.cs",
                "Sin nombre"
            ]
        );
    }
}
