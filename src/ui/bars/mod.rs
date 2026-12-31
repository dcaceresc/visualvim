use crate::i18n::tr;
mod menu;
mod status;
use crate::{
    app::tasks::Tasks,
    core::dotnet::runner::{Action, Session},
    ui::dialogs::selector::Selector,
    ui::{self, Focus},
};
use crossterm::event::KeyCode;
pub use menu::Menu;
use ratatui::{
    Frame,
    layout::Rect,
    style::Style,
    widgets::{Block, Paragraph},
};
pub use status::{Document, Status};
use unicode_width::UnicodeWidthStr;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hit {
    Menu(usize),
    Item(usize, usize),
    File(crate::ui::dialogs::files::Action),
    Output,
    Shell,
    Lazygit,
    Github(crate::ui::dialogs::github::View),
    Layout(crate::ui::layout::Action),
    Group(&'static str),
    Theme(usize),
    Options(crate::ui::dialogs::settings::Action),
    Symbols(crate::ui::editor::symbols::Action),
    Search(KeyCode),
    Mode(crate::ui::editor::navigation::Mode),
    Result(u64, usize),
    Document(crate::ui::editor::navigation::Button),
    Home(KeyCode),
    Key(u8),
    Help,
    Task(usize),
}

#[derive(Default)]
pub struct Bars(Vec<(Rect, Hit)>);

impl Bars {
    pub fn warning(&mut self, frame: &mut Frame, msg: &str, focus: Focus, mode: &str) {
        let area = frame.area();
        if area.is_empty() {
            return;
        }
        let y = area.height - 1;
        self.0.retain(|(rect, _)| rect.y != y);
        let start = status::badge(focus, mode).0.width() as u16;
        frame.render_widget(
            Paragraph::new(format!(" ! {msg}")).style(ui::theme().conflict),
            Rect::new(start, y, area.width.saturating_sub(start), 1),
        );
    }
    pub fn controls(&self) -> impl Iterator<Item = (Rect, Hit)> + '_ {
        self.0.iter().copied()
    }

    fn button(&mut self, f: &mut Frame, area: &mut Rect, text: &str, style: Style, hit: Hit) {
        let width = text.width() as u16;
        if width > area.width {
            return;
        }
        let rect = Rect::new(area.x, area.y, width, 1);
        f.render_widget(Paragraph::new(text).style(style), rect);
        self.0.push((rect, hit));
        area.x += width;
        area.width -= width;
    }

    fn toolbar(&mut self, f: &mut Frame, session: Session, target: &str, query: Option<&str>) {
        let w = f.area().width;
        let mut area = Rect::new(0, 0, w, 1);
        f.render_widget(Block::default().style(ui::theme().bar), area);
        if session.action.is_none() {
            self.header(f, area, target, query);
            return;
        }
        let (state, style) = if session.stopping {
            (
                if session.attached() {
                    tr("Desconectando")
                } else {
                    tr("Deteniendo")
                },
                ui::theme().warning,
            )
        } else if session.building {
            (tr("Compilando"), ui::theme().warning)
        } else if session.paused {
            (tr("En pausa"), ui::theme().conflict)
        } else {
            match session.action {
                None => (tr("Listo"), ui::theme().secondary),
                Some(Action::Watch) => ("Hot Reload", ui::theme().run),
                Some(Action::Debug) => (tr("Depurando"), ui::theme().run),
                Some(Action::Attach(_)) => (tr("Adjunto"), ui::theme().run),
                Some(Action::Build) => (tr("Compilando"), ui::theme().warning),
                Some(Action::Run) => (tr("En ejecución"), ui::theme().run),
            }
        };
        let mut actions = Vec::new();
        if !session.stopping {
            if session.building {
                actions.push((tr(" Cancelar "), tr(" Cancelar "), 4, ui::theme().error));
            } else {
                if session.paused {
                    actions.push((tr(" F5 Continuar "), " F5 ", 7, ui::theme().run));
                }
                if session.attached() {
                    actions.push((
                        tr(" Desconectar "),
                        tr(" Desconectar "),
                        4,
                        ui::theme().error,
                    ));
                } else {
                    actions.push((tr(" ■ Detener "), tr(" Detener "), 4, ui::theme().error));
                }
                if session.paused {
                    actions.extend([
                        (tr(" F10 Avanzar "), " F10 ", 9, ui::theme().accent),
                        (tr(" F11 Entrar "), " F11 ", 10, ui::theme().accent),
                        (tr(" ⇧F11 Salir "), " ⇧F11 ", 11, ui::theme().accent),
                    ]);
                } else if !session.attached() {
                    actions.push((tr(" ↻ Reiniciar "), " ↻ ", 3, ui::theme().accent));
                }
            }
        }
        let state = format!(" {state} ");
        let mut free = (w as usize)
            .saturating_sub(state.width() + actions.iter().map(|a| a.1.width()).sum::<usize>());
        let target = format!(" F2 {target} ");
        let reserve = target.width().min(if session.paused { 14 } else { 28 });
        for (full, short, _, _) in &mut actions {
            let cost = full.width() - short.width();
            if free >= reserve + cost {
                free -= cost;
                *short = full;
            }
        }
        let label = clip(&target, free);
        if label.width() >= 4 {
            self.button(f, &mut area, &label, ui::theme().accent, Hit::Key(2));
            ui::gradient(f, Rect::new(0, 0, area.x, 1), true);
        }
        let sw = state.width() as u16;
        if sw <= area.width {
            f.render_widget(
                Paragraph::new(state).style(style),
                Rect::new(area.x, 0, sw, 1),
            );
            area.x += sw;
            area.width -= sw;
        }
        for (_, text, index, style) in actions {
            self.button(f, &mut area, text, style, Hit::Task(index));
        }
    }

    pub fn render(
        &mut self,
        f: &mut Frame,
        tasks: &Tasks,
        selector: &Selector,
        focus: Focus,
        status: Status<'_>,
    ) -> Session {
        self.0.clear();
        let session = tasks.runner.session();
        let area = f.area();
        if area.is_empty() {
            return session;
        }
        if status.header {
            let target = match tasks
                .runner
                .last
                .as_ref()
                .filter(|_| session.action.is_some())
            {
                None => selector.destination(),
                Some(task) => {
                    let name = task
                        .target
                        .file_stem()
                        .unwrap_or_default()
                        .to_string_lossy();
                    match task.action {
                        Action::Attach(pid) => format!("PID {pid} · {name}"),
                        Action::Build => format!("{name} / {}", task.configuration),
                        _ => format!(
                            "{name} / {} / {}",
                            task.profile.as_deref().unwrap_or(tr("Sin perfil")),
                            task.configuration
                        ),
                    }
                }
            };
            self.toolbar(f, session, &target, status.query);
        }
        if let Some(branch) = status.render(f, tasks, selector, focus, session) {
            self.0.push((branch, Hit::Lazygit));
        }
        session
    }
}

fn clip(text: &str, width: usize) -> String {
    let mut s: String = text.chars().filter(|c| !c.is_control()).collect();
    if s.width() > width {
        let mut end = 0;
        for (idx, ch) in s.char_indices() {
            if s[..idx + ch.len_utf8()].width() >= width {
                break;
            }
            end = idx + ch.len_utf8();
        }
        s.truncate(end);
        if width > 0 {
            s.push('…')
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};
    fn toolbar(width: u16, session: Session) -> (String, Bars) {
        let mut term = Terminal::new(TestBackend::new(width, 1)).unwrap();
        let mut bars = Bars::default();
        term.draw(|f| bars.toolbar(f, session, "Example / test / Debug", None))
            .unwrap();
        let text = term
            .backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect();
        (text, bars)
    }
    #[test]
    fn header_fits_small_and_large_terminals() {
        for width in 1..=180 {
            let mut term = Terminal::new(TestBackend::new(width, 1)).unwrap();
            let mut bars = Bars::default();
            term.draw(|f| bars.toolbar(f, Session::default(), "Example / test / Release", None))
                .unwrap();
            assert!(bars.0.windows(2).all(|a| a[0].0.right() <= a[1].0.x));
            assert!(bars.0.iter().all(|(r, _)| r.right() <= width));
            if width >= 100 {
                let content: String = term
                    .backend()
                    .buffer()
                    .content
                    .iter()
                    .map(|c| c.symbol())
                    .collect();
                assert!(
                    content.contains("Ctrl+P") && content.contains("Release"),
                    "{width}: {content}"
                );
                assert_eq!(
                    bars.0
                        .iter()
                        .filter(|(_, h)| matches!(h, Hit::Menu(_)))
                        .count(),
                    9
                );
            }
        }
    }
    #[test]
    fn idle_and_running_have_distinct_controls() {
        let (line, bars) = toolbar(145, Session::default());
        assert!(line.contains("Example / test / Debug"));
        assert!(!line.contains("Detener"));
        assert!(line.contains("Ctrl+P"));
        assert!(bars.0.iter().any(|(_, h)| matches!(h, Hit::Menu(_))));
        assert!(bars.0.iter().any(|(_, h)| *h == Hit::Key(3)));
        let running = Session {
            action: Some(Action::Run),
            ..Default::default()
        };
        for width in 38..=145 {
            let (line, bars) = toolbar(width, running);
            assert!(!line.contains("Depurar"));
            for task in [3, 4] {
                assert!(bars.0.iter().any(|(_, h)| *h == Hit::Task(task)));
            }
            assert!(bars.0.windows(2).all(|a| a[0].0.right() <= a[1].0.x));
        }
    }
    #[test]
    fn paused_attach_preserves_safe_disconnect() {
        for width in [52, 53, 71, 72, 80, 81, 120] {
            let (line, bars) = toolbar(
                width,
                Session {
                    action: Some(Action::Attach(42)),
                    paused: true,
                    ..Default::default()
                },
            );
            assert!(line.contains("Desconectar") && line.contains("En pausa"));
            assert!(!line.contains("Detener") && !line.contains("Reiniciar"));
            if width >= 80 {
                assert!(line.contains("F5 Continuar"));
            }
            for task in [7, 4, 9, 10, 11] {
                assert!(bars.0.iter().any(|(_, h)| *h == Hit::Task(task)));
            }
        }
        assert_eq!(clip("visión\n界abc", 8), "visión…");
    }
}
