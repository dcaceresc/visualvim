//! Pointer capture for the toolbar, status bar and welcome links.
use crate::{
    core::dotnet::runner::Session,
    ui::bars::Hit,
    ui::editor::navigation::Button,
    ui::{self, Focus},
};
use crossterm::event::{Event, MouseButton::Left, MouseEventKind as Mouse};
use ratatui::{buffer::Buffer, layout::Rect};

type Target = (Rect, Hit);

#[derive(Default)]
pub struct Pointer {
    controls: Vec<Target>,
    session: Session,
    focus: Option<Focus>,
    highlighted: Option<Target>,
    // Keep consuming the drag and release even after leaving the button.
    captured: bool,
    tab_drag: Option<u64>,
}

#[derive(Debug, PartialEq)]
pub enum Outcome {
    Pass,
    Consume,
    Activate(Hit),
}

impl Pointer {
    pub fn visual(&self) -> (Option<Target>, bool) {
        (self.highlighted, self.captured)
    }
    pub fn handle(&mut self, event: &Event, session: Session) -> Outcome {
        if session != self.session {
            self.highlighted = None;
            self.controls.clear();
            self.tab_drag = None;
        }
        let Event::Mouse(m) = event else {
            self.highlighted = None;
            if self.tab_drag.take().is_some()
                && matches!(event, Event::Key(k) if k.code == crossterm::event::KeyCode::Esc)
            {
                return Outcome::Consume;
            }
            if matches!(event, Event::FocusLost | Event::FocusGained) {
                return Outcome::Consume;
            }
            return Outcome::Pass;
        };
        let target = self
            .controls
            .iter()
            .copied()
            .find(|(r, _)| r.contains((m.column, m.row).into()));
        let tab = match target {
            Some((_, Hit::Document(Button::Select(id))))
                if self.focus != Some(Focus::Documents) =>
            {
                Some(id)
            }
            _ => None,
        };
        match m.kind {
            Mouse::Down(crossterm::event::MouseButton::Right) => {
                return tab.map_or(Outcome::Pass, |id| {
                    Outcome::Activate(Hit::Document(Button::Manage(id)))
                });
            }
            Mouse::Down(Left) => {
                self.tab_drag = tab;
                self.highlighted = target;
                // Outside clicks dismiss the menu. Keep their release out of Neovim.
                self.captured = target.is_some() || self.focus == Some(Focus::Menu);
                if target.is_none() {
                    return Outcome::Pass;
                }
            }
            Mouse::Up(Left) if self.captured => {
                self.captured = false;
                if let Some(from) = self.tab_drag.take() {
                    self.highlighted = None;
                    return match tab {
                        Some(to) if from != to => {
                            Outcome::Activate(Hit::Document(Button::Move(from, to)))
                        }
                        Some(_) => Outcome::Activate(Hit::Document(Button::Select(from))),
                        None => Outcome::Consume,
                    };
                }
                if let Some((_, hit)) = self.highlighted.take().filter(|t| Some(*t) == target) {
                    return Outcome::Activate(hit);
                }
            }
            Mouse::Drag(Left) | Mouse::Moved if self.captured => {
                if self.tab_drag.is_some() {
                    self.highlighted = target.filter(|_| tab.is_some());
                } else if target != self.highlighted {
                    self.highlighted = None;
                }
            }
            Mouse::Moved => self.highlighted = target,
            _ => {
                self.highlighted = None;
                return Outcome::Pass;
            }
        }
        Outcome::Consume
    }

    pub fn render(
        &mut self,
        buf: &mut Buffer,
        session: Session,
        focus: Focus,
        controls: impl Iterator<Item = Target>,
    ) {
        self.controls.clear();
        if focus == Focus::Menu {
            self.controls
                .extend(controls.filter(|(_, hit)| matches!(hit, Hit::Menu(_) | Hit::Item(_, _))));
        } else if focus == Focus::Documents {
            self.controls
                .extend(controls.filter(|(_, hit)| matches!(hit, Hit::Document(_))));
        } else if focus == Focus::Search {
            self.controls.extend(controls.filter(|(_, hit)| {
                matches!(hit, Hit::Search(_) | Hit::Mode(_) | Hit::Result(_, _))
            }));
        } else if focus == Focus::Symbols {
            self.controls
                .extend(controls.filter(|(_, hit)| matches!(hit, Hit::Symbols(_))));
        } else if focus == Focus::Options {
            self.controls
                .extend(controls.filter(|(_, hit)| matches!(hit, Hit::Options(_))));
        } else if focus == Focus::Theme {
            self.controls
                .extend(controls.filter(|(_, hit)| matches!(hit, Hit::Theme(_))));
        } else if !focus.modal() {
            self.controls.extend(controls);
        }
        if session != self.session || self.focus != Some(focus) {
            self.highlighted = None;
            self.tab_drag = None;
        }
        self.focus = Some(focus);
        self.session = session;
        if let Some(target) = self.highlighted {
            if self.controls.contains(&target) {
                buf.set_style(
                    target.0,
                    if self.captured {
                        ui::theme().pressed
                    } else {
                        ui::theme().hover
                    },
                );
            } else {
                self.highlighted = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseEvent};
    use ratatui::style::Modifier;

    const BUTTON: Target = (Rect::new(1, 0, 6, 1), Hit::Task(4));
    const HOME: Target = (Rect::new(7, 0, 4, 1), Hit::Home(KeyCode::F(3)));

    fn mouse(kind: Mouse, column: u16) -> Event {
        Event::Mouse(MouseEvent {
            kind,
            column,
            row: 0,
            modifiers: KeyModifiers::NONE,
        })
    }

    fn draw(p: &mut Pointer, focus: Focus) -> Buffer {
        let mut buf = Buffer::empty(Rect::new(0, 0, 12, 1));
        p.render(
            &mut buf,
            Session::default(),
            focus,
            [BUTTON, HOME].into_iter(),
        );
        buf
    }

    #[test]
    fn changed_search_results_cancel_an_in_progress_click() {
        let mut p = Pointer::default();
        let session = Session::default();
        let mut buf = Buffer::empty(Rect::new(0, 0, 16, 1));
        for revision in 1..=2 {
            p.render(
                &mut buf,
                session,
                Focus::Search,
                [(BUTTON.0, Hit::Result(revision, 0))].into_iter(),
            );
            let kind = if revision == 1 {
                Mouse::Down(Left)
            } else {
                Mouse::Up(Left)
            };
            assert_eq!(p.handle(&mouse(kind, 2), session), Outcome::Consume);
        }
    }

    #[test]
    fn closing_menu_does_not_forward_release_to_editor() {
        let mut p = Pointer::default();
        let session = Session::default();
        draw(&mut p, Focus::Menu);
        assert_eq!(
            p.handle(&mouse(Mouse::Down(Left), 2), session),
            Outcome::Pass
        );
        draw(&mut p, Focus::Editor);
        assert_eq!(
            p.handle(&mouse(Mouse::Up(Left), 2), session),
            Outcome::Consume
        );
    }

    #[test]
    fn hover_and_press_have_distinct_cues() {
        let mut p = Pointer::default();
        let s = Session::default();
        draw(&mut p, Focus::Editor);
        assert_eq!(p.handle(&mouse(Mouse::Moved, 2), s), Outcome::Consume);
        let mut hover = draw(&mut p, Focus::Editor);
        assert_eq!(Some(hover[(1, 0)].bg), ui::theme().hover.bg);
        ui::theme().finish(&mut hover);
        assert!(hover[(6, 0)].modifier.contains(Modifier::UNDERLINED));
        assert!(!hover[(7, 0)].modifier.contains(Modifier::UNDERLINED));
        assert_eq!(p.handle(&mouse(Mouse::Down(Left), 2), s), Outcome::Consume);
        let mut pressed = draw(&mut p, Focus::Editor);
        ui::theme().finish(&mut pressed);
        assert!(pressed[(6, 0)].modifier.contains(Modifier::BOLD));
        let up = mouse(Mouse::Up(Left), 6);
        assert_eq!(p.handle(&up, s), Outcome::Activate(BUTTON.1));
        assert_eq!(p.handle(&up, s), Outcome::Pass);
    }

    #[test]
    fn tab_drag_cancels_on_escape_and_never_activates_close() {
        let mut p = Pointer::default();
        let session = Session::default();
        for escape in [true, false] {
            let mut buf = Buffer::empty(Rect::new(0, 0, 12, 1));
            p.render(
                &mut buf,
                session,
                Focus::Editor,
                [
                    (BUTTON.0, Hit::Document(Button::Select(1))),
                    (
                        HOME.0,
                        Hit::Document(if escape {
                            Button::Select(2)
                        } else {
                            Button::Close(2)
                        }),
                    ),
                ]
                .into_iter(),
            );
            p.handle(&mouse(Mouse::Down(Left), 1), session);
            p.handle(&mouse(Mouse::Drag(Left), 8), session);
            if escape {
                assert_eq!(
                    p.handle(
                        &Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
                        session
                    ),
                    Outcome::Consume
                );
            }
            assert_eq!(
                p.handle(&mouse(Mouse::Up(Left), 8), session),
                Outcome::Consume
            );
        }
    }

    #[test]
    fn leaving_or_interrupting_a_press_cancels_even_after_returning() {
        let s = Session::default();
        for interrupt in [
            mouse(Mouse::Drag(Left), 7),
            mouse(Mouse::Moved, 0),
            Event::Resize(80, 24),
            Event::FocusLost,
            Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
        ] {
            let mut p = Pointer::default();
            draw(&mut p, Focus::Editor);
            p.handle(&mouse(Mouse::Down(Left), 1), s);
            p.handle(&interrupt, s);
            p.handle(&mouse(Mouse::Drag(Left), 1), s);
            assert_eq!(p.handle(&mouse(Mouse::Up(Left), 1), s), Outcome::Consume);
        }
    }

    #[test]
    fn controls_are_invalidated_by_modal_focus_or_a_changed_session() {
        let s = Session::default();
        let mut p = Pointer::default();
        let down = mouse(Mouse::Down(Left), 2);
        let up = mouse(Mouse::Up(Left), 2);
        draw(&mut p, Focus::Editor);
        p.handle(&down, s);
        draw(&mut p, Focus::Help);
        assert_eq!(p.handle(&up, s), Outcome::Consume);
        assert_eq!(p.handle(&down, s), Outcome::Pass);
        draw(&mut p, Focus::Editor);
        p.handle(&down, s);
        assert_eq!(
            p.handle(
                &up,
                Session {
                    stopping: true,
                    ..s
                }
            ),
            Outcome::Consume
        );
    }

    #[test]
    fn release_on_another_control_cannot_trigger_either_command() {
        let s = Session::default();
        let mut p = Pointer::default();
        draw(&mut p, Focus::Editor);
        let up = mouse(Mouse::Up(Left), 8);
        p.handle(&mouse(Mouse::Down(Left), 1), s);
        assert_eq!(p.handle(&up, s), Outcome::Consume);
        p.handle(&mouse(Mouse::Down(Left), 7), s);
        assert_eq!(p.handle(&up, s), Outcome::Activate(HOME.1));
        assert_eq!(p.handle(&mouse(Mouse::Down(Left), 0), s), Outcome::Pass);
        assert_eq!(p.handle(&up, s), Outcome::Pass);
    }
}
