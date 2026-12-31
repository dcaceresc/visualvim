//! Unified file, text, symbol and command search.
use crate::i18n::tr;
use crate::{
    core::workspace::search::{self, Hit},
    ui::{
        self,
        bars::Hit as Control,
        editor::navigation::{Choice, Mode, label},
    },
};
use crossterm::event::KeyCode as Key;
use ratatui::{
    Frame,
    layout::Rect,
    text::{Line, Span},
    widgets::{Clear, Paragraph},
};
use std::path::Path;
use unicode_width::UnicodeWidthStr;
pub(in crate::ui) struct Search {
    pub(in crate::ui) mode: Mode,
    pub(in crate::ui) choices: Vec<Choice>,
    pub(in crate::ui) symbol_version: Option<u64>,
    pub(in crate::ui) term: String,
    pub(in crate::ui) hits: Vec<Hit>,
    pub(in crate::ui) index: usize,
    pub(in crate::ui) bounds: Rect,
    pub(in crate::ui) controls: Vec<(Rect, Control)>,
    pub(in crate::ui) offset: usize,
    pub(in crate::ui) status: String,
    pub(in crate::ui) enter_pending: bool,
    pub(in crate::ui) requested: Option<usize>,
    pub(in crate::ui) preview: Option<search::Preview>,
}

impl Search {
    pub(in crate::ui) fn render(
        &mut self,
        f: &mut Frame,
        symbols: &crate::ui::editor::symbols::Symbols,
        root: &Path,
        revision: u64,
    ) -> Option<search::PreviewRequest> {
        let mut request = None;
        self.controls.clear();
        let width = f.area().width;
        let height = f.area().height.saturating_sub(2).min(18);
        let w = width.min(132);
        let rect = Rect::new((width - w) / 2, 1, w, height);
        let scope = crate::core::workspace::name(root);
        let title = match self.mode {
            Mode::Symbols => tr_format!(" Símbolos · {} ", " Symbols · {} ", symbols.source()),
            Mode::Commands => tr(" Comandos ").into(),
            _ if w < 46 => {
                if self.mode == Mode::Text {
                    tr(" F7 Texto ").into()
                } else {
                    tr(" F3 Archivos ").into()
                }
            }
            _ => tr_format!(
                " Buscar · {} ",
                " Search · {} ",
                ui::middle(
                    scope,
                    w.saturating_sub(if w < 62 { 34 } else { 20 }) as usize
                )
            ),
        };
        let count = if !self.mode.local() && self.len() == search::LIMIT {
            tr_format!("Límite de {}", "Limit of {}", search::LIMIT)
        } else if self.len() == 1 {
            tr("1 resultado").into()
        } else {
            tr_format!("{} resultados", "{} results", self.len())
        };
        let footer = if self.len() == 0 {
            tr(" Tab modo · Esc volver ").to_owned()
        } else if w < 46 {
            tr(" Enter abrir · Tab modo · Esc volver ").to_owned()
        } else {
            tr_format!(
                " {count} · Enter abrir · Tab modo · Esc volver ",
                " {count} · Enter open · Tab mode · Esc back "
            )
        };
        let block = ui::popup(&title).title_bottom(footer);
        let inner = block.inner(rect);
        f.render_widget(Clear, rect);
        f.render_widget(block, rect);
        if inner.is_empty() {
            return request;
        }
        self.render_input(f, inner);
        let split = inner.width >= 86 && !self.hits.is_empty() && inner.height >= 5;
        let left = if split {
            inner.width * 2 / 5
        } else {
            inner.width
        };
        self.bounds = Rect::new(inner.x, inner.y + 1, left, inner.height - 1);
        if split && let Some(hit) = self.hits.get(self.index) {
            if self.requested != Some(self.index) {
                self.requested = Some(self.index);
                self.preview = None;
                request = Some(search::PreviewRequest {
                    revision,
                    index: self.index,
                    path: hit.path.clone(),
                    line: hit.line,
                });
            }
            let x = self.bounds.right() + 1;
            let width = inner.right() - x;
            for y in self.bounds.y..self.bounds.bottom() {
                f.render_widget(
                    Span::styled("│", ui::theme().secondary),
                    Rect::new(x - 1, y, 1, 1),
                );
            }
            let title = tr_format!(
                " Vista previa · {}",
                " Preview · {}",
                label(crate::core::workspace::name(&hit.path))
            );
            f.render_widget(
                Span::styled(ui::middle(&title, width as usize), ui::theme().accent),
                Rect::new(x, self.bounds.y, width, 1),
            );
            let height = self.bounds.height - 1;
            if let Some(p) = &self.preview {
                let pos = p.rows.iter().position(|(n, _)| *n == hit.line).unwrap_or(0);
                let offset = (pos + 1).saturating_sub(height as usize);
                for (i, (n, text)) in p.rows.iter().skip(offset).take(height as usize).enumerate() {
                    let current = *n > 0 && *n == hit.line;
                    let style = if current {
                        ui::theme().current
                    } else {
                        ui::theme().panel
                    };
                    let line = if *n == 0 {
                        Line::from(text.as_str())
                    } else {
                        preview_line(*n, text, width, current.then_some(hit))
                    };
                    f.render_widget(
                        Paragraph::new(line).style(style),
                        Rect::new(x, self.bounds.y + 1 + i as u16, width, 1),
                    );
                }
                if p.rows.is_empty() {
                    f.render_widget(
                        tr("Archivo vacío"),
                        Rect::new(x, self.bounds.y + 1, width, 1),
                    );
                }
            }
        }
        if self.len() == 0 {
            f.render_widget(Span::styled(&self.status, ui::theme().warning), self.bounds);
        }
        let count = self.bounds.height as usize;
        self.offset = self
            .offset
            .min(self.index)
            .max((self.index + 1).saturating_sub(count));
        if self.mode.local() {
            self.render_choices(f, revision);
            return request;
        }
        for (i, h) in self.hits.iter().enumerate().skip(self.offset).take(count) {
            let mut line = label(crate::core::workspace::name(&h.path));
            if self.mode == Mode::Text {
                line.push_str(&format!(":{}", h.line));
            }
            let folder = h
                .path
                .strip_prefix(root)
                .ok()
                .and_then(|path| path.parent())
                .filter(|p| !p.as_os_str().is_empty());
            if let Some(folder) = folder {
                line.push_str(&format!("  ·  {}", label(&folder.display().to_string())));
            }
            if self.mode == Mode::Text
                && !split
                && let Some((_, excerpt)) = h.label.split_once("  ")
            {
                line.push_str(&format!("  {}", label(excerpt)));
            }
            let line = ui::middle(&line, left.saturating_sub(2) as usize);
            let rect = Rect::new(inner.x, self.bounds.y + (i - self.offset) as u16, left, 1);
            ui::row(f, rect, &line, ui::theme().panel, i == self.index);
            self.controls.push((rect, Control::Result(revision, i)));
        }
        request
    }

    pub fn len(&self) -> usize {
        if self.mode.local() {
            self.choices.len()
        } else {
            self.hits.len()
        }
    }

    fn render_choices(&mut self, f: &mut Frame, revision: u64) {
        let width = self.bounds.width.saturating_sub(2) as usize;
        for (i, c) in self
            .choices
            .iter()
            .enumerate()
            .skip(self.offset)
            .take(self.bounds.height as usize)
        {
            let rect = Rect::new(
                self.bounds.x,
                self.bounds.y + (i - self.offset) as u16,
                self.bounds.width,
                1,
            );
            let suffix = if c.enabled {
                c.detail.clone()
            } else {
                tr_format!("No disponible  {}", "Unavailable  {}", c.detail)
            };
            let suffix = ui::middle(&suffix, width.saturating_sub(8));
            let name = ui::middle(&c.name, width.saturating_sub(suffix.width() + 1));
            let gap = width.saturating_sub(name.width() + suffix.width());
            let style = if c.enabled {
                ui::theme().panel
            } else {
                ui::theme().secondary
            };
            ui::row(
                f,
                rect,
                &format!("{name}{}{suffix}", " ".repeat(gap)),
                style,
                i == self.index,
            );
            if c.enabled {
                self.controls.push((rect, Control::Result(revision, i)));
            }
        }
    }
}

fn preview_line<'a>(number: u64, text: &'a str, width: u16, hit: Option<&Hit>) -> Line<'a> {
    use unicode_segmentation::UnicodeSegmentation;
    use unicode_width::UnicodeWidthStr;
    let prefix = format!("{number:>4}  ");
    let available = usize::from(width).saturating_sub(prefix.width());
    let mut spans = vec![Span::styled(prefix, ui::theme().secondary)];
    // ripgrep returns UTF-8 byte offsets. The file may have changed since the search.
    if let Some(hit) = hit
        && !hit.matched_text.is_empty()
        && let Some((before, rest)) = text.split_at_checked(hit.column as usize)
        && let Some(after) = rest.strip_prefix(&hit.matched_text)
    {
        let matched = &rest[..hit.matched_text.len()];
        if before.width() + matched.width() > available {
            let mut room = available
                .saturating_sub(matched.width() + 1)
                .min(available / 3);
            let mut start = before.len();
            for (idx, g) in before.grapheme_indices(true).rev() {
                let Some(left) = room.checked_sub(g.width()) else {
                    break;
                };
                start = idx;
                room = left;
            }
            if start > 0 && available > matched.width() {
                spans.push(Span::raw("…"));
            }
            spans.push(Span::raw(&before[start..]));
        } else {
            spans.push(Span::raw(before));
        }
        spans.push(Span::styled(matched, ui::theme().conflict));
        spans.push(Span::raw(after));
    } else {
        spans.push(Span::raw(text));
    }
    Line::from(spans)
}

impl Search {
    fn render_input(&mut self, f: &mut Frame, inner: Rect) {
        use unicode_width::UnicodeWidthStr;
        let theme = ui::theme();
        let mut field = Rect::new(inner.x, inner.y, inner.width, 1);
        let mut close = field;
        if field.width >= 6 {
            field.width -= 3;
            close.x = field.right();
            close.width = 3;
            f.render_widget(" × ", close);
            self.controls.push((close, Control::Search(Key::Esc)));
        }
        // Keep room for the query on small terminals by using the title row.
        let mut title = Rect::new(inner.x, inner.y - 1, inner.width, 1);
        for (mode, label) in [
            (Mode::Commands, tr(" Comandos ")),
            (Mode::Symbols, tr(" Símbolos ")),
            (Mode::Text, tr(" F7 Texto ")),
            (Mode::Files, tr(" F3 Archivos ")),
        ] {
            let target = if inner.width < 60 && mode.local() {
                &mut title
            } else {
                &mut field
            };
            let width = label.width() as u16;
            if target.width < width + if target.y == inner.y { 10 } else { 15 } {
                continue;
            }
            target.width -= width;
            let button = Rect::new(target.right(), target.y, width, 1);
            let active = self.mode == mode;
            let style = if active {
                theme.focused_tab
            } else {
                theme.inactive_tab
            };
            let caption = if active {
                format!(">{}", label.trim_end())
            } else {
                label.to_owned()
            };
            f.render_widget(Paragraph::new(caption).style(style), button);
            self.controls.push((button, Control::Mode(mode)));
        }
        let query = ui::input_line(" > ", &self.term, field.width);
        f.render_widget(
            Paragraph::new(query).style(theme.section.patch(theme.accent)),
            field,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_preserves_unicode_and_marks_only_the_original_match() {
        let before = "界é".repeat(20);
        let hit = Hit {
            path: "archivo".into(),
            line: 7,
            column: before.len() as u64,
            matched_text: "área".into(),
            label: String::new(),
        };
        let text = format!("{before}área");
        let line = preview_line(7, &text, 18, Some(&hit));
        assert!(line.width() <= 18);
        assert!(
            line.spans
                .iter()
                .any(|s| s.content == "área" && s.style == ui::theme().conflict)
        );
        let edited = preview_line(7, "cambio", 18, Some(&hit));
        assert!(edited.spans.iter().all(|s| s.style != ui::theme().conflict));
    }
}
