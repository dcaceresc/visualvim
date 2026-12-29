use super::{Bars, Hit};
use crate::{
    layout::{Action, Panels},
    pointer::Outcome,
    tasks::Tasks,
    ui,
};
use crossterm::event::{Event, KeyCode as Key, KeyEventKind, KeyModifiers, MouseEventKind};
use ratatui::{
    Frame,
    layout::Rect,
    text::{Line, Span},
    widgets::{Clear, Paragraph},
};
use unicode_width::UnicodeWidthStr;

type Entry = (&'static str, &'static str, Hit);
const GROUPS: &[(&str, &[Entry])] = &[
    (
        "Archivo",
        &[
            ("Abrir archivo", "Ctrl+P", Hit::Key(3)),
            ("Guardar", "Ctrl+S", Hit::Save),
            ("Documentos abiertos", "Alt+O", Hit::Home(Key::Char('o'))),
            ("Proyecto y perfil", "F2", Hit::Key(2)),
        ],
    ),
    (
        "Editar",
        &[
            ("Buscar texto", "F7", Hit::Key(7)),
            ("Buscar archivo", "Ctrl+P", Hit::Key(3)),
            (
                "Ir al tipo",
                "Alt+C",
                Hit::Symbols(crate::symbols::Action::Types),
            ),
            (
                "Ir al miembro",
                "Alt+N",
                Hit::Symbols(crate::symbols::Action::Members),
            ),
            (
                "Opciones…",
                "Alt+,",
                Hit::Options(crate::settings::Action::Open),
            ),
        ],
    ),
    (
        "Ver",
        &[
            ("Explorador", "F1", Hit::Key(1)),
            ("Panel inferior", "F4", Hit::Key(4)),
            ("Terminal", "Alt+J", Hit::Shell),
            ("Problemas", "", Hit::Task(14)),
            ("Mostrar u ocultar panel", "", Hit::Task(5)),
            ("", "Alt+Z", Hit::Layout(Action::Zoom)),
            ("", "", Hit::Layout(Action::TreeSide)),
            ("", "", Hit::Layout(Action::SwapBottom)),
            ("", "", Hit::Layout(Action::PinTree)),
            ("", "", Hit::Layout(Action::PinBottom)),
            ("", "", Hit::Layout(Action::Reset)),
        ],
    ),
    (
        "Git",
        &[("Rama y cambios", "Alt+G", Hit::Home(Key::Char('g')))],
    ),
    (
        "Compilar",
        &[
            ("Compilar", "Ctrl+Mayús+B", Hit::Task(0)),
            ("Ejecutar", "Ctrl+F5", Hit::Task(1)),
            ("Hot Reload", "", Hit::Task(2)),
            ("Problema siguiente", "F8", Hit::Task(6)),
        ],
    ),
    (
        "Depurar",
        &[
            ("Depurar o continuar", "F5", Hit::Task(7)),
            ("Alternar breakpoint", "F9", Hit::Task(8)),
            ("Avanzar", "F10", Hit::Task(9)),
            ("Entrar", "F11", Hit::Task(10)),
            ("Salir de llamada", "Mayús+F11", Hit::Task(11)),
            ("Adjuntar a PID", "", Hit::Task(12)),
            ("Detener o desconectar", "", Hit::Task(4)),
        ],
    ),
    (
        "Herramientas",
        &[
            ("Tareas .NET", "F6", Hit::Key(6)),
            ("Tema de color", "Alt+T", Hit::Home(Key::Char('t'))),
        ],
    ),
    (
        "Ventana",
        &[
            ("Dividir verticalmente", "Alt+V", Hit::Group("vertical")),
            ("Dividir horizontalmente", "Alt+S", Hit::Group("horizontal")),
            ("Grupo siguiente", "Alt+W", Hit::Group("next")),
            ("Grupo anterior", "Alt+B", Hit::Group("previous")),
            ("Igualar tamaños", "Alt+=", Hit::Group("equal")),
            ("Cerrar grupo", "Alt+Q", Hit::Group("hide")),
        ],
    ),
    ("Ayuda", &[("Atajos del editor", "Alt+H", Hit::Help)]),
];

const ROOT: usize = GROUPS.len();

#[derive(Default)]
pub struct Menu {
    page: Option<usize>,
    index: usize,
}

impl Menu {
    pub fn open(&self) -> bool {
        self.page.is_some()
    }

    fn items(&self, tasks: &Tasks) -> Vec<Entry> {
        let Some(page) = self.page else { return vec![] };
        if page == ROOT {
            return GROUPS
                .iter()
                .enumerate()
                .map(|(i, (label, _))| (*label, "›", Hit::Menu(i)))
                .collect();
        }
        let session = tasks.runner.session();
        GROUPS[page]
            .1
            .iter()
            .copied()
            .filter(|(_, _, hit)| match hit {
                Hit::Task(i) => tasks.enabled(session, *i),
                _ => true,
            })
            .collect()
    }

    fn show(&mut self, page: Option<usize>) {
        self.page = page;
        self.index = 0;
    }

    // Resolve menu input before the editor and dialogs see the event.
    pub fn handle(&mut self, event: &Event, outcome: Outcome, tasks: &Tasks) -> Outcome {
        let key = match event {
            Event::Key(k) if k.kind != KeyEventKind::Release => Some(k),
            _ => None,
        };
        if self.page.is_none()
            && outcome == Outcome::Pass
            && let Some(k) = key
            && k.modifiers == KeyModifiers::ALT
        {
            let hit = match k.code {
                Key::Char('c') => Some(Hit::Symbols(crate::symbols::Action::Types)),
                Key::Char('n') => Some(Hit::Symbols(crate::symbols::Action::Members)),
                Key::Char(',') => Some(Hit::Options(crate::settings::Action::Open)),
                Key::Char('z') => Some(Hit::Layout(Action::Zoom)),
                Key::Char('v') => Some(Hit::Group("vertical")),
                Key::Char('s') => Some(Hit::Group("horizontal")),
                Key::Char('w') => Some(Hit::Group("next")),
                Key::Char('b') => Some(Hit::Group("previous")),
                Key::Char('=') => Some(Hit::Group("equal")),
                Key::Char('q') => Some(Hit::Group("hide")),
                _ => None,
            };
            if let Some(hit) = hit {
                return if k.kind == KeyEventKind::Press {
                    Outcome::Activate(hit)
                } else {
                    Outcome::Consume
                };
            }
        }
        if key.is_some_and(|k| k.code == Key::Char('m') && k.modifiers == KeyModifiers::ALT) {
            self.show(self.page.is_none().then_some(0));
            return Outcome::Consume;
        }
        if let Outcome::Activate(Hit::Menu(page)) = outcome {
            self.show((self.page != Some(page)).then_some(page));
            return Outcome::Consume;
        }
        let Some(page) = self.page else {
            return outcome;
        };
        if let Outcome::Activate(Hit::Item(group, i)) = outcome {
            if group == page {
                self.index = i;
                return self.choose(tasks);
            }
            return Outcome::Consume;
        }
        let count = self.items(tasks).len().max(1);
        match key.map(|k| k.code) {
            Some(Key::Esc) => self.show(None),
            Some(Key::Home) => self.index = 0,
            Some(Key::End) => self.index = count - 1,
            Some(Key::Right) if page == ROOT => return self.choose(tasks),
            Some(Key::Left | Key::BackTab) => self.show(Some((page + ROOT - 1) % ROOT)),
            Some(Key::Right | Key::Tab) => self.show(Some((page + 1) % ROOT)),
            Some(Key::Up) => self.index = (self.index + count - 1) % count,
            Some(Key::Down) => self.index = (self.index + 1) % count,
            Some(Key::Enter) => return self.choose(tasks),
            _ if matches!(event, Event::Mouse(m) if matches!(m.kind, MouseEventKind::Down(_)))
                && outcome == Outcome::Pass =>
            {
                self.show(None)
            }
            _ => {}
        }
        Outcome::Consume
    }

    fn choose(&mut self, tasks: &Tasks) -> Outcome {
        let Some(&(_, _, action)) = self.items(tasks).get(self.index) else {
            return Outcome::Consume;
        };
        if let Hit::Menu(page) = action {
            self.show(Some(page));
            Outcome::Consume
        } else {
            self.show(None);
            Outcome::Activate(action)
        }
    }
}

impl Bars {
    pub(super) fn header(
        &mut self,
        f: &mut Frame,
        mut area: Rect,
        target: &str,
        branch: Option<&str>,
        query: Option<&str>,
    ) {
        let theme = ui::theme();
        let full = area.width >= 100;
        let logo = if area.width >= 118 {
            " VisualVim TUI "
        } else {
            " VV "
        };
        self.button(f, &mut area, logo, theme.section, Hit::Key(2));
        ui::gradient(f, Rect::new(0, 0, area.x, 1), true);
        if full {
            for (i, (label, _)) in GROUPS.iter().enumerate() {
                let pad = if f.area().width < 107 { "" } else { " " };
                self.button(
                    f,
                    &mut area,
                    &format!("{pad}{label} "),
                    theme.panel,
                    Hit::Menu(i),
                );
            }
        } else {
            self.button(f, &mut area, " Menú ", theme.panel, Hit::Menu(ROOT));
        }
        let prompt = if area.width >= 58 {
            "Buscar archivos  Ctrl+P"
        } else if area.width >= 38 {
            "Buscar  Ctrl+P"
        } else {
            "Ctrl+P"
        };
        let size = (prompt.width() as u16 + 4).max(area.width.saturating_sub(48).min(44));
        if area.width >= size {
            let text = query.map_or_else(|| prompt.to_owned(), |s| ui::input_line("", s, size - 4));
            let field = format!(
                "[ {text}{} ]",
                " ".repeat((size as usize - 4).saturating_sub(text.width()))
            );
            self.button(
                f,
                &mut area,
                &field,
                if query.is_some() {
                    theme.focused_tab
                } else {
                    theme.section.patch(theme.secondary)
                },
                Hit::Key(3),
            );
        }
        let git = branch.filter(|_| area.width >= 24).map(|b| {
            let limit = area.width.saturating_sub(21).min(16);
            format!(" [{}] ", ui::middle(b, limit as usize))
        });
        let available = area.width - git.as_ref().map_or(0, |s| s.width() as u16);
        let project = ui::middle(&format!(" F2 {target} "), available as usize);
        area.x += available.saturating_sub(project.width() as u16);
        area.width = f.area().width - area.x;
        if let Some(label) = git {
            self.button(f, &mut area, &label, theme.run, Hit::Home(Key::Char('g')));
        }
        self.button(f, &mut area, &project, theme.accent, Hit::Key(2));
    }

    pub fn dropdown(&mut self, f: &mut Frame, menu: &Menu, tasks: &Tasks, panels: &Panels) {
        let Some(page) = menu.page else { return };
        let anchor = self
            .0
            .iter()
            .find(|(_, h)| *h == Hit::Menu(page) || *h == Hit::Menu(ROOT))
            .map(|(r, _)| *r);
        if let Some(rect) = anchor {
            f.buffer_mut().set_style(rect, ui::theme().header);
        }
        let mut items = menu.items(tasks);
        for (name, _, hit) in &mut items {
            if let Hit::Layout(action) = hit {
                *name = panels.label(*action);
            }
        }
        let title = GROUPS.get(page).map_or("Menú", |g| g.0);
        let width = items
            .iter()
            .map(|(name, shortcut, _)| name.width() + shortcut.width() + 7)
            .max()
            .unwrap_or(0)
            .max(22)
            .min(f.area().width as usize) as u16;
        let height = (items.len() as u16 + 2).min(f.area().height.saturating_sub(2));
        let x = anchor.map_or(0, |r| r.x).min(f.area().width - width);
        let area = Rect::new(x, 1, width, height);
        let title = format!(" {title} · ← → ");
        let block = ui::popup(&title);
        let inner = block.inner(area);
        f.render_widget(Clear, area);
        f.render_widget(block, area);
        let first = (menu.index + 1).saturating_sub(inner.height as usize);
        for (i, (text, shortcut, _)) in items
            .iter()
            .enumerate()
            .skip(first)
            .take(inner.height as usize)
        {
            let rect = Rect::new(inner.x, inner.y + (i - first) as u16, inner.width, 1);
            let selected = i == menu.index;
            let theme = ui::theme();
            let style = if selected {
                theme.selected
            } else {
                theme.panel
            };
            let room = inner.width.saturating_sub(3) as usize;
            let hint = if room > text.width() + shortcut.width() {
                *shortcut
            } else {
                ""
            };
            let label = ui::middle(text, room - hint.width());
            let gap = room - label.width() - hint.width();
            let line = Line::from(vec![
                Span::raw(if selected { "> " } else { "  " }),
                Span::raw(label),
                Span::raw(" ".repeat(gap)),
                Span::styled(hint, if selected { style } else { theme.secondary }),
            ]);
            f.render_widget(Paragraph::new(line).style(style), rect);
            self.0.push((rect, Hit::Item(page, i)));
        }
    }
}
