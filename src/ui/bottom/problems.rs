use crate::i18n::tr;
use crate::{
    core::dotnet::runner::{Diagnostic, Location, Output},
    core::workspace::name,
    ui::{self, Focus},
};
use crossterm::event::{KeyCode as Key, MouseButton, MouseEvent, MouseEventKind as Mouse};
use ratatui::{
    Frame,
    layout::Rect,
    text::Span,
    widgets::{Block, Paragraph},
};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

#[derive(Default, Clone, Copy, PartialEq)]
enum Filter {
    #[default]
    All,
    Errors,
    Warnings,
}

#[derive(Default)]
pub struct Problems {
    pub open: Option<bool>,
    filter: Filter,
    selected: Option<usize>,
    offset: usize,
    tabs: [Rect; 3],
    rows: Rect,
}

fn summary(d: &Diagnostic, width: usize) -> String {
    let mark = if d.warning { "!" } else { "×" };
    let (file, position) = if let Some(loc) = &d.location {
        (name(&loc.file), format!("{}:{}", loc.line, loc.column))
    } else {
        ("", tr("sin ubicación").to_owned())
    };
    let file = ui::middle(file, (width / 3).min(30));
    let prefix = format!("{mark} {}  {file}  {position}  ", d.code);
    let remaining = width.saturating_sub(prefix.width());
    if d.message.width() <= remaining {
        format!("{prefix}{}", d.message)
    } else {
        let mut space = remaining.saturating_sub(1);
        let text: String = d
            .message
            .graphemes(true)
            .take_while(|g| {
                if g.width() > space {
                    return false;
                }
                space -= g.width();
                true
            })
            .collect();
        format!("{prefix}{text}…")
    }
}

impl Problems {
    pub fn visible(&self, out: &Output) -> bool {
        self.open.unwrap_or(out.errors > 0)
    }

    fn indices(&self, out: &Output) -> Vec<usize> {
        // Keep stable IDs when a later error moves ahead of existing warnings.
        let mut rows = Vec::new();
        for warning in [false, true] {
            if (warning && self.filter == Filter::Errors)
                || (!warning && self.filter == Filter::Warnings)
            {
                continue;
            }
            rows.extend(
                out.problems
                    .iter()
                    .enumerate()
                    .filter(|(_, d)| d.warning == warning)
                    .map(|(i, _)| i),
            );
        }
        rows
    }

    fn cycle(&mut self) {
        self.filter = match self.filter {
            Filter::All => Filter::Errors,
            Filter::Errors => Filter::Warnings,
            Filter::Warnings => Filter::All,
        };
        self.selected = None;
        self.offset = 0;
    }

    pub fn next(&mut self, out: &Output) -> Option<Location> {
        self.open = Some(true);
        let rows = self.indices(out);
        let start = rows
            .iter()
            .position(|i| Some(*i) == self.selected)
            .map_or(0, |p| p + 1);
        for &i in rows.iter().cycle().skip(start).take(rows.len()) {
            if let Some(loc) = &out.problems[i].location {
                self.selected = Some(i);
                return Some(loc.clone());
            }
        }
        None
    }

    pub fn header_click(&mut self, m: &MouseEvent) -> bool {
        let Some(i) = self
            .tabs
            .iter()
            .position(|r| r.contains((m.column, m.row).into()))
        else {
            return false;
        };
        if i == 2 {
            self.cycle();
        }
        self.open = Some(i != 1);
        true
    }

    pub fn input(
        &mut self,
        out: &Output,
        key: Option<Key>,
        mouse: Option<&MouseEvent>,
    ) -> Option<Location> {
        if let Some(Key::Char('f')) = key {
            self.cycle();
            return None;
        }
        let rows = self.indices(out);
        let last = rows.len().checked_sub(1)?;
        let current = rows
            .iter()
            .position(|i| Some(*i) == self.selected)
            .unwrap_or(0);
        let (pos, jump) = match (key, mouse.map(|m| m.kind)) {
            (Some(Key::Up | Key::Char('k')), _) => (current.saturating_sub(1), false),
            (Some(Key::Down | Key::Char('j')), _) => ((current + 1).min(last), false),
            (Some(Key::Home), _) => (0, false),
            (Some(Key::End), _) => (last, false),
            (Some(Key::Enter), _) => (current, true),
            (_, Some(Mouse::ScrollUp)) => (current.saturating_sub(3), false),
            (_, Some(Mouse::ScrollDown)) => ((current + 3).min(last), false),
            (_, Some(Mouse::Down(MouseButton::Left))) => {
                let m = mouse?;
                if !self.rows.contains((m.column, m.row).into()) {
                    return None;
                }
                (self.offset + usize::from(m.row - self.rows.y), true)
            }
            _ => return None,
        };
        let id = *rows.get(pos)?;
        self.selected = Some(id);
        if jump {
            out.problems[id].location.clone()
        } else {
            None
        }
    }

    pub fn header(&mut self, f: &mut Frame, r: Rect, out: &Output, focus: Focus) {
        self.tabs = [Rect::default(); 3];
        f.render_widget(Block::default().style(ui::theme().bar), r);
        let problems = self.visible(out);
        let active = usize::from(!problems);
        let mut x = r.x;
        let count = out.problems.len();
        let title = if count == 0 {
            tr("Problemas").to_owned()
        } else {
            tr_format!("Problemas ({count})", "Problems ({count})")
        };
        let filter = match self.filter {
            Filter::All => tr("Todos"),
            Filter::Errors => tr("Errores"),
            Filter::Warnings => tr("Avisos"),
        };
        let output = if !problems && r.width >= 60 {
            tr("Salida de compilación")
        } else {
            tr("Salida")
        };
        for (i, label) in [title, output.to_owned(), format!("f {filter}")]
            .into_iter()
            .enumerate()
        {
            if i == 2 && !problems {
                break;
            }
            let focused = matches!(focus, Focus::Problems | Focus::Output);
            let (mark, style) = ui::tab(active == i, focused);
            let (mark, style) = if active == i && !focused {
                (
                    if problems { "!" } else { "≡" },
                    style.add_modifier(ratatui::style::Modifier::BOLD),
                )
            } else {
                (mark, style)
            };
            let text = format!("{mark} {label} ");
            let width = (text.width() as u16).min(r.right() - x);
            let rect = Rect::new(x, r.y, width, 1);
            self.tabs[i] = rect;
            f.render_widget(Paragraph::new(text).style(style), rect);
            x += width;
        }
        let info = if problems && count > 0 {
            format!("× {}  ! {}   ", out.errors, count - out.errors)
        } else {
            String::new()
        };
        let state = if out.debug.paused {
            tr("En pausa")
        } else {
            out.phase.as_str()
        };
        let state = state.split(" · ").next().unwrap_or_default();
        let space = usize::from(r.right() - x);
        let mut status = format!(" {info}{state}");
        for hint in [tr("   Tab cambiar  F8 siguiente"), tr("   Tab  F8"), ""] {
            if status.width() + hint.width() <= space {
                status.push_str(hint);
                break;
            }
        }
        f.render_widget(Paragraph::new(status), Rect::new(x, r.y, r.right() - x, 1));
    }

    pub fn render(&mut self, f: &mut Frame, panel: Rect, out: &Output, focused: bool) {
        let rows = self.indices(out);
        if rows.is_empty() {
            self.rows = Rect::default();
            let msg = if !out.problems.is_empty() {
                tr(" Sin coincidencias · f cambiar filtro")
            } else if out.phase.starts_with(tr("Fall")) || out.phase.starts_with("Error") {
                tr(" Falló sin diagnósticos reconocidos · Tab ver salida")
            } else {
                tr(" Sin diagnósticos reconocidos · Tab ver salida")
            };
            f.render_widget(Paragraph::new(msg).style(ui::theme().secondary), panel);
            return;
        }
        let pos = rows
            .iter()
            .position(|i| Some(*i) == self.selected)
            .unwrap_or(0);
        let selected = &out.problems[rows[pos]];
        let path = selected
            .location
            .as_ref()
            .map(|loc| loc.file.display().to_string())
            .unwrap_or_else(|| selected.source.clone());
        let detail = format!(" {path}");
        let height = if panel.height >= 3 && !path.is_empty() {
            detail
                .width()
                .div_ceil(panel.width.max(1) as usize)
                .min((panel.height - 2) as usize) as u16
        } else {
            0
        };
        self.rows = Rect::new(panel.x, panel.y, panel.width, panel.height - height);
        let count = self.rows.height as usize;
        self.offset = self
            .offset
            .min(pos)
            .max((pos + 1).saturating_sub(count))
            .min(rows.len().saturating_sub(count));
        for (j, &id) in rows.iter().skip(self.offset).take(count).enumerate() {
            let d = &out.problems[id];
            let r = Rect::new(panel.x, panel.y + j as u16, panel.width, 1);
            let current = j + self.offset == pos;
            let style = if d.warning {
                ui::theme().warning
            } else {
                ui::theme().error
            };
            ui::list_row(
                f,
                r,
                &summary(d, panel.width.saturating_sub(2) as usize),
                style,
                current,
                focused,
            );
        }
        if height > 0 {
            let area = Rect::new(panel.x, self.rows.bottom(), panel.width, height);
            f.render_widget(Block::default().style(ui::theme().bar), area);
            let mut chars = detail.graphemes(true).peekable();
            for y in area.y..area.bottom() {
                let mut space = area.width as usize;
                let mut line = String::new();
                while let Some(&g) = chars.peek() {
                    if g.width() > space {
                        break;
                    }
                    line.push_str(g);
                    space -= g.width();
                    chars.next();
                }
                if y + 1 == area.bottom() && chars.peek().is_some() {
                    line = ui::middle(&path, area.width as usize);
                }
                f.render_widget(
                    Span::styled(line, ui::theme().secondary),
                    Rect::new(area.x, y, area.width, 1),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};
    use std::sync::Arc;

    fn example() -> Output {
        let mut out = Output::default();
        for (warning, code, line, col) in [(true, "CS1030", 9, 10), (false, "CS1525", 8, 14)] {
            let file = std::path::PathBuf::from("a".repeat(129)).join("Program.cs");
            out.problems.push(Arc::new(Diagnostic {
                code: code.into(),
                warning,
                message: "El término de expresión ';' no es válido".into(),
                source: String::new(),
                location: Some(Location {
                    file,
                    line,
                    column: col,
                }),
            }));
        }
        out.errors = 1;
        out
    }

    #[test]
    fn long_path_does_not_displace_code_or_position() {
        let out = example();
        let mut list = Problems::default();
        for width in [52, 53, 71, 72, 80, 81, 120, 145] {
            let mut t = Terminal::new(TestBackend::new(width, 6)).unwrap();
            t.draw(|f| list.render(f, f.area(), &out, true)).unwrap();
            let screen: String = t
                .backend()
                .buffer()
                .content
                .iter()
                .map(|c| c.symbol())
                .collect();
            assert!(screen.starts_with("> × CS1525  Program.cs  8:14"));
            assert!(screen.contains("! CS1030"));
            assert!(
                screen.contains(
                    &out.problems[0]
                        .location
                        .as_ref()
                        .unwrap()
                        .file
                        .display()
                        .to_string()
                )
            );
        }
    }

    #[test]
    fn filtered_navigation_skips_unlocated_messages_and_wraps() {
        let mut out = example();
        let missing = Diagnostic {
            warning: false,
            code: "MSB1003".into(),
            source: "MSBUILD".into(),
            message: "Missing project".into(),
            location: None,
        };
        out.problems.insert(0, Arc::new(missing));
        let mut list = Problems::default();
        assert_eq!(list.next(&out).unwrap().line, 8);
        assert_eq!(list.input(&out, Some(Key::Enter), None).unwrap().column, 14);
        assert_eq!(list.next(&out).unwrap().line, 9);
        assert_eq!(list.next(&out).unwrap().line, 8);
        list.cycle();
        assert_eq!(list.next(&out).unwrap().line, 8);
        list.cycle();
        assert_eq!(list.next(&out).unwrap().line, 9);
        assert!(list.next(&Output::default()).is_none());
    }
}
