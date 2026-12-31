use crate::i18n::tr;
use crate::{
    core::dap::{StackFrame, View},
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
use unicode_width::UnicodeWidthStr;

#[derive(Default)]
struct Pane {
    bounds: Rect,
    index: usize,
    offset: usize,
}
impl Pane {
    fn align(&mut self, len: usize) {
        self.index = self.index.min(len.saturating_sub(1));
        let count = usize::from(self.bounds.height);
        self.offset = self
            .offset
            .min(self.index)
            .max((self.index + 1).saturating_sub(count))
            .min(len.saturating_sub(count));
    }
    fn move_by(&mut self, n: isize, len: usize) {
        self.index = self.index.saturating_add_signed(n);
        self.align(len);
    }
}

#[derive(Default)]
pub struct Inspection {
    panes: [Pane; 2],
    tabs: [Rect; 3],
    active: usize,
}

fn method_name(method: &str) -> String {
    if method.ends_with(".MoveNext")
        && let Some((prefix, _)) = method.rsplit_once(">d__")
        && let Some((_, original)) = prefix.rsplit_once('<')
        && !original.is_empty()
    {
        return original.into();
    }
    if let Some((_, local)) = method.rsplit_once(">g__") {
        return local.split('|').next().unwrap_or(local).into();
    }
    if let Some((caller, _)) = method.rsplit_once(">b__") {
        let owner = caller
            .rsplit('<')
            .next()
            .unwrap_or(caller)
            .trim_end_matches(">$");
        return format!("{owner} · lambda");
    }
    // Keep class and member names, ignoring dots inside generic arguments.
    let mut depth = 0u32;
    let mut names = method.rsplit(|c| {
        match c {
            '>' => depth += 1,
            '<' => depth = depth.saturating_sub(1),
            _ => {}
        }
        c == '.' && depth == 0
    });
    let member = names.next().unwrap_or_default();
    if let Some(class) = names.next() {
        let class = class
            .split_once('<')
            .filter(|(base, _)| !base.is_empty())
            .map_or(class, |(base, _)| base);
        format!("{class}.{member}")
    } else {
        member.into()
    }
}

fn brief(frame: &StackFrame, width: usize) -> String {
    let method = frame
        .name
        .split_once('(')
        .map_or(frame.name.as_str(), |(s, _)| s);
    let method = method.rsplit_once('!').map_or(method, |(_, s)| s);
    let method = method_name(method);
    if let Some((path, line)) = &frame.source {
        let location = format!("{}:{line}", name(path.as_ref()));
        let location = ui::middle(&location, width.saturating_sub(2));
        let room = width.saturating_sub(location.width() + 2);
        format!("{location}  {}", ui::middle(&method, room))
    } else {
        ui::middle(&method, width)
    }
}

impl Inspection {
    pub fn focus(&self) -> Focus {
        if self.active == 0 {
            Focus::Variables
        } else {
            Focus::Stack
        }
    }
    pub fn header_click(&mut self, m: &MouseEvent) -> Option<bool> {
        let i = self
            .tabs
            .iter()
            .position(|r| r.contains((m.column, m.row).into()))?;
        if i < 2 {
            self.active = i;
        }
        Some(i == 2)
    }
    pub fn tab(&mut self, logs: bool) -> bool {
        if logs {
            self.active = 0;
            false
        } else if self.active == 0 {
            self.active = 1;
            false
        } else {
            true
        }
    }

    pub fn input(
        &mut self,
        view: &View,
        key: Option<Key>,
        mouse: Option<&MouseEvent>,
    ) -> Option<i64> {
        if let Some(Key::Left | Key::Right) = key {
            self.active = usize::from(key == Some(Key::Right));
            return None;
        }
        let mut target = self.active;
        if let Some(m) = mouse {
            target = self
                .panes
                .iter()
                .position(|p| p.bounds.contains((m.column, m.row).into()))?;
        }
        let pane = &mut self.panes[target];
        let len = if target == 0 {
            view.locals.len()
        } else {
            view.stack.len()
        };
        let mut inspect = false;
        match (key, mouse.map(|m| m.kind)) {
            (Some(Key::Up | Key::Char('k')), _) => pane.move_by(-1, len),
            (Some(Key::Down | Key::Char('j')), _) => pane.move_by(1, len),
            (Some(Key::Home), _) => pane.index = 0,
            (Some(Key::End), _) => pane.index = len.saturating_sub(1),
            (Some(Key::Enter), _) => inspect = true,
            (_, Some(Mouse::ScrollUp)) => pane.move_by(-3, len),
            (_, Some(Mouse::ScrollDown)) => pane.move_by(3, len),
            (_, Some(Mouse::Down(MouseButton::Left))) => {
                self.active = target;
                let i = pane.offset + usize::from(mouse?.row - pane.bounds.y);
                if i < len {
                    pane.index = i;
                    inspect = true;
                }
            }
            _ => {}
        }
        if inspect && target == 1 {
            let item = view.stack.get(pane.index)?;
            item.source.as_ref()?;
            self.panes[0].index = 0;
            self.panes[0].offset = 0;
            return Some(item.id);
        }
        None
    }

    pub fn render(&mut self, f: &mut Frame, area: Rect, view: &View, focus: Focus, logs: bool) {
        let wide = area.width >= 80;
        let split = (u32::from(area.width) * 2 / 5) as u16;
        let active = if logs { 2 } else { self.active };
        let focused = matches!(focus, Focus::Variables | Focus::Stack | Focus::Output);
        f.render_widget(Block::default().style(ui::theme().panel), area);
        f.render_widget(
            Block::default().style(ui::theme().bar),
            Rect::new(area.x, area.y, area.width, 1),
        );
        let mut x = 0;
        let headings = [
            format!("Variables ({})", view.locals.len()),
            tr_format!("Pila ({})", "Stack ({})", view.stack.len()),
            tr("Salida").to_owned(),
        ];
        for (i, title) in headings.iter().enumerate() {
            if wide && i == 1 {
                x = split;
            }
            let (mark, style) = ui::tab(i == active, focused);
            let text = format!("{mark} {title} ");
            let width = (text.width() as u16).min(area.width.saturating_sub(x));
            let rect = Rect::new(area.x + x, area.y, width, 1);
            self.tabs[i] = rect;
            f.render_widget(Paragraph::new(text).style(style), rect);
            x += width;
        }
        let hint = if active == 1 {
            tr(" Tab cambiar · Enter marco ")
        } else {
            tr(" Tab cambiar ")
        };
        if hint.width() <= usize::from(area.width - x) {
            f.render_widget(
                Paragraph::new(hint)
                    .right_aligned()
                    .style(ui::theme().secondary),
                Rect::new(area.x + x, area.y, area.width - x, 1),
            );
        }
        if logs {
            return;
        }
        for (side, pane) in self.panes.iter_mut().enumerate() {
            if !wide && self.active != side {
                pane.bounds = Rect::default();
                continue;
            }
            let (x, width) = if !wide {
                (0, area.width)
            } else if side == 0 {
                (0, split)
            } else {
                (split, area.width - split)
            };
            let x = area.x + x;
            pane.bounds = Rect::new(x, area.y + 1, width, area.height.saturating_sub(1));
            let len = if side == 0 {
                view.locals.len()
            } else {
                view.stack.len()
            };
            pane.align(len);
            if len == 0 {
                f.render_widget(
                    Span::styled(
                        if side == 0 {
                            tr("  Sin variables")
                        } else {
                            tr("  Sin marcos")
                        },
                        ui::theme().secondary,
                    ),
                    pane.bounds,
                );
            }
            for (j, i) in (pane.offset..len)
                .take(pane.bounds.height as usize)
                .enumerate()
            {
                let rect = Rect::new(x, pane.bounds.y + j as u16, width, 1);
                let at_cursor = side == self.active && i == pane.index;
                let selected = focused && at_cursor;
                let room = width.saturating_sub(2) as usize;
                if side == 0 {
                    let v = &view.locals[i];
                    let text = format!("{} = {}", v.name, v.value);
                    let kind = if v.kind.width() + text.width() + 3 <= room {
                        v.kind.as_str()
                    } else {
                        ""
                    };
                    ui::list_row(
                        f,
                        rect,
                        &ui::middle(&text, room),
                        ui::theme().panel,
                        at_cursor,
                        focused,
                    );
                    if !kind.is_empty() {
                        let w = kind.width() as u16;
                        let style = if selected {
                            ui::theme().selected
                        } else {
                            ui::theme().accent
                        };
                        f.render_widget(
                            Span::styled(kind, style),
                            Rect::new(rect.right() - w - 1, rect.y, w, 1),
                        );
                    }
                } else {
                    let frame = &view.stack[i];
                    let current = view.inspected == Some(frame.id);
                    let mark = if current { "•" } else { " " };
                    let label = format!(
                        "{mark}{:>2}  {}",
                        i + 1,
                        brief(frame, room.saturating_sub(5))
                    );
                    let style = if current {
                        ui::theme().current
                    } else if frame.source.is_some() {
                        ui::theme().panel
                    } else {
                        ui::theme().secondary
                    };
                    ui::list_row(f, rect, &label, style, at_cursor, focused);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::dap::Local;
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn readable_names_keep_the_method_and_source() {
        assert_eq!(
            method_name("Server.<ProcessRequests>d__236<App.Context>.MoveNext"),
            "ProcessRequests"
        );
        assert_eq!(
            method_name("Program.<<Main>$>g__Increment|0_0"),
            "Increment"
        );
        assert_eq!(method_name("Program.<>c.<<Main>$>b__0_1"), "Main · lambda");
        assert_eq!(
            method_name("A.B.Handler<A.B.Context>.MoveNext"),
            "Handler.MoveNext"
        );
        let frame = StackFrame {
            id: 1,
            name: "Application.Core.Api.GetCustomer(int id)".into(),
            source: Some(("Program.cs".into(), 123)),
        };
        assert_eq!(brief(&frame, 38), "Program.cs:123  Api.GetCustomer");
    }

    #[test]
    fn panels_scroll_independently_and_collapse_at_narrow_widths() {
        let mut view = View::default();
        for i in 0..12 {
            view.locals.push(Local {
                name: format!("item{i}"),
                value: i.to_string(),
                kind: "int".into(),
            });
            view.stack.push(StackFrame {
                id: i,
                name: format!("Call{i}"),
                source: Some(("App.cs".into(), 1)),
            });
        }
        for width in [52, 79, 80, 120] {
            let mut t = Terminal::new(TestBackend::new(width, 5)).unwrap();
            let mut panel = Inspection::default();
            t.draw(|f| panel.render(f, f.area(), &view, Focus::Variables, false))
                .unwrap();
            assert_eq!(panel.panes[1].bounds.is_empty(), width < 80);
            panel.input(&view, Some(Key::End), None);
            t.draw(|f| panel.render(f, f.area(), &view, Focus::Variables, false))
                .unwrap();
            assert_eq!(panel.panes[0].offset, 8);
            assert!(!panel.tab(false));
            t.draw(|f| panel.render(f, f.area(), &view, Focus::Stack, false))
                .unwrap();
            panel.input(&view, Some(Key::Down), None);
            assert_eq!(panel.input(&view, Some(Key::Enter), None), Some(1));
            assert!(panel.tab(false));
            assert!(!panel.tab(true));
            assert_eq!(panel.panes[1].index, 1);
        }
    }
}
