use super::{Bars, Hit};
use crate::i18n::tr;
use crate::ui::dialogs::files::Action as File;
use crate::ui::dialogs::github::View;
use crate::{
    app::tasks::Tasks,
    event::pointer::Outcome,
    ui,
    ui::layout::{Action, Panels},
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
const GROUPS: &[(&str, &[Entry]); ROOT] = &[
    (
        "Archivo",
        &[
            ("Nuevo", "›", Hit::Menu(NEW)),
            ("Abrir", "›", Hit::Menu(OPEN)),
            ("Guardar", "Ctrl+S", Hit::File(File::Save)),
            ("Guardar como…", "", Hit::File(File::SaveAs)),
            ("Guardar todo", "Ctrl+Mayús+S", Hit::File(File::SaveAll)),
            ("Salir", "Alt+F4", Hit::File(File::Exit)),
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
                Hit::Symbols(crate::ui::editor::symbols::Action::Types),
            ),
            (
                "Ir al miembro",
                "Alt+N",
                Hit::Symbols(crate::ui::editor::symbols::Action::Members),
            ),
            (
                "Opciones…",
                "Alt+,",
                Hit::Options(crate::ui::dialogs::settings::Action::Open),
            ),
        ],
    ),
    (
        "Ver",
        &[
            ("Explorador", "F1", Hit::Key(1)),
            ("Salida", "F4", Hit::Output),
            ("Terminal", "Alt+J", Hit::Shell),
            ("Problemas", "", Hit::Task(14)),
            ("Mostrar u ocultar panel", "", Hit::Task(5)),
            ("", "Alt+Z", Hit::Layout(Action::Zoom)),
            ("", "", Hit::Layout(Action::TreeSide)),
            ("", "", Hit::Layout(Action::PinTree)),
            ("", "", Hit::Layout(Action::PinBottom)),
            ("", "", Hit::Layout(Action::Reset)),
        ],
    ),
    (
        "Git",
        &[
            ("Abrir Lazygit", "Alt+G", Hit::Lazygit),
            (
                "GitHub · Ver issues abiertos",
                "",
                Hit::Github(View::Issues),
            ),
            (
                "GitHub · Ver todos los issues",
                "",
                Hit::Github(View::AllIssues),
            ),
            (
                "GitHub · Ver pull requests abiertos",
                "",
                Hit::Github(View::Pulls),
            ),
            (
                "GitHub · Ver todos los pull requests",
                "",
                Hit::Github(View::AllPulls),
            ),
        ],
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

const ROOT: usize = 9;
const NEW: usize = ROOT + 1;
const OPEN: usize = ROOT + 2;
const SUBMENUS: &[(&str, &[Entry])] = &[
    (
        "Archivo · Nuevo",
        &[("Proyecto o solución", "Ctrl+Mayús+N", Hit::File(File::New))],
    ),
    (
        "Archivo · Abrir",
        &[
            (
                "Proyecto o solución",
                "Ctrl+Mayús+O",
                Hit::File(File::Project),
            ),
            ("Carpeta", "Ctrl+Mayús+Alt+O", Hit::File(File::Folder)),
            ("Archivo", "Ctrl+O", Hit::File(File::Open)),
        ],
    ),
];

fn group(page: usize) -> Option<&'static (&'static str, &'static [Entry])> {
    if page >= NEW {
        SUBMENUS.get(page - NEW)
    } else {
        GROUPS.get(page)
    }
}

#[derive(Default)]
pub struct Menu {
    pub lazygit_issue: Option<&'static str>,
    page: Option<usize>,
    index: usize,
}

impl Menu {
    pub fn open(&self) -> bool {
        self.page.is_some()
    }

    pub fn commands(
        &self,
        tasks: &Tasks,
        panels: &Panels,
        selector: &crate::ui::dialogs::selector::Selector,
        symbols: &crate::ui::editor::symbols::Symbols,
    ) -> Vec<crate::ui::editor::navigation::Choice> {
        use crate::core::dotnet::runner::Action as Run;
        let session = tasks.runner.session();
        GROUPS
            .iter()
            .chain(SUBMENUS)
            .flat_map(|(group, items)| {
                items
                    .iter()
                    .filter(|(_, _, action)| !matches!(action, Hit::Menu(_)))
                    .map(move |&(label, key, action)| {
                        let group = tr(group);
                        let key = tr(key);
                        let label = match action {
                            Hit::Layout(a) => panels.label(a),
                            _ => tr(label),
                        };
                        let enabled = match action {
                            Hit::Lazygit => self.lazygit_issue.is_none(),
                            Hit::Symbols(_) => symbols.available(),
                            Hit::Task(i) => {
                                tasks.enabled(session, i)
                                    && match i {
                                        0 => selector.task(Run::Build).is_ok(),
                                        1 | 2 => selector.task(Run::Run).is_ok(),
                                        7 if session.action.is_none() => {
                                            selector.task(Run::Debug).is_ok()
                                        }
                                        _ => true,
                                    }
                            }
                            _ => true,
                        };
                        crate::ui::editor::navigation::Choice {
                            name: format!("{group} · {label}"),
                            detail: if key.is_empty() { "—" } else { key }.into(),
                            action,
                            enabled,
                        }
                    })
            })
            .collect()
    }

    fn items(&self, tasks: &Tasks) -> Vec<Entry> {
        let Some(page) = self.page else { return vec![] };
        if page == ROOT {
            return GROUPS
                .iter()
                .enumerate()
                .map(|(i, (label, _))| (tr(label), "›", Hit::Menu(i)))
                .collect();
        }
        let session = tasks.runner.session();
        group(page)
            .unwrap()
            .1
            .iter()
            .map(|&(name, key, hit)| (tr(name), tr(key), hit))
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
        if let Some(k) = key
            && let Some(action) = File::shortcut(k)
        {
            self.show(None);
            return if k.kind == KeyEventKind::Press {
                Outcome::Activate(Hit::File(action))
            } else {
                Outcome::Consume
            };
        }
        if self.page.is_none()
            && outcome == Outcome::Pass
            && let Some(k) = key
            && k.modifiers == KeyModifiers::ALT
        {
            let hit = match k.code {
                Key::Char('c') => Some(Hit::Symbols(crate::ui::editor::symbols::Action::Types)),
                Key::Char('n') => Some(Hit::Symbols(crate::ui::editor::symbols::Action::Members)),
                Key::Char(',') => Some(Hit::Options(crate::ui::dialogs::settings::Action::Open)),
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
            if group == page || (group == 0 && page >= NEW) {
                self.page = Some(group);
                self.index = i;
                return self.choose(tasks);
            }
            return Outcome::Consume;
        }
        let count = self.items(tasks).len().max(1);
        match key.map(|k| k.code) {
            Some(Key::Esc | Key::Left | Key::BackTab) if page >= NEW => {
                self.show(Some(0));
                self.index = page - NEW;
            }
            Some(Key::Right | Key::Tab) if page >= NEW => self.show(Some(1)),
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
        query: Option<&str>,
    ) {
        let theme = ui::theme();
        let full = area.width >= 100;
        let logo = match area.width {
            118.. => " VisualVim TUI ",
            66..=99 => " VisualVim ",
            _ => " VV ",
        };
        self.button(f, &mut area, logo, theme.section, Hit::Key(2));
        ui::gradient(f, Rect::new(0, 0, area.x, 1), true);
        if full {
            for (i, (label, _)) in GROUPS.iter().enumerate() {
                let label = tr(label);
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
            self.button(f, &mut area, tr(" Menú "), theme.panel, Hit::Menu(ROOT));
        }
        // Allocate the smallest search control first. Preserve the
        // complete destination before expanding the placeholder.
        let space = area.width as usize;
        let mut target = format!(" F2 {target} ");
        if target.width() + 10 > space {
            target = target.replace(tr(" / Sin perfil / "), " / ");
        }
        let size = space.saturating_sub(target.width()).clamp(10, 44);
        if size <= space {
            let room = size - 4;
            let text = if let Some(term) = query {
                ui::input_line("", term, room as u16)
            } else {
                let hint = "Ctrl+P";
                let caption = [tr("Búsqueda unificada"), tr("Buscar"), ""]
                    .into_iter()
                    .find(|s| s.width() + hint.width() + 2 <= room)
                    .unwrap_or("");
                format!(
                    "{caption}{}{hint}",
                    " ".repeat(room - caption.width() - hint.width())
                )
            };
            let field = format!(
                "[ {text}{} ]",
                " ".repeat(room.saturating_sub(text.width()))
            );
            self.button(
                f,
                &mut area,
                &field,
                if query.is_some() {
                    theme.focused_tab
                } else {
                    theme.retained.patch(theme.secondary)
                },
                Hit::Key(3),
            );
        }
        let project = ui::middle(&target, area.width as usize);
        area.x += area.width.saturating_sub(project.width() as u16);
        area.width = project.width() as u16;
        self.button(f, &mut area, &project, theme.accent, Hit::Key(2));
    }

    pub fn dropdown(&mut self, f: &mut Frame, menu: &Menu, tasks: &Tasks, panels: &Panels) {
        let Some(page) = menu.page else { return };
        let anchor_page = if page >= NEW { 0 } else { page };
        let anchor = self
            .0
            .iter()
            .find(|(_, h)| *h == Hit::Menu(anchor_page) || *h == Hit::Menu(ROOT))
            .map(|(r, _)| *r);
        if let Some(rect) = anchor {
            f.buffer_mut().set_style(rect, ui::theme().header);
        }
        let mut items = menu.items(tasks);
        for (name, _, hit) in &mut items {
            if *hit == Hit::Lazygit
                && let Some(issue) = menu.lazygit_issue
            {
                *name = issue;
            }
            if let Hit::Layout(action) = hit {
                *name = panels.label(*action);
            }
        }
        let title = group(page).map_or(tr("Menú"), |g| tr(g.0));
        let width = items
            .iter()
            .map(|(name, shortcut, _)| name.width() + shortcut.width() + 7)
            .max()
            .unwrap_or(0)
            .max(22)
            .min(f.area().width as usize) as u16;
        let height = (items.len() as u16 + 2).min(f.area().height.saturating_sub(2));
        let mut x = anchor.map_or(0, |r| r.x).min(f.area().width - width);
        let mut y = 1;
        if page >= NEW {
            let parent = Menu {
                page: Some(0),
                index: page - NEW,
                ..Menu::default()
            };
            let parent_width = GROUPS[0]
                .1
                .iter()
                .map(|(n, k, _)| tr(n).width() + tr(k).width() + 7)
                .max()
                .unwrap() as u16;
            if x + parent_width + width <= f.area().width {
                self.dropdown(f, &parent, tasks, panels);
                x += parent_width;
                y += (page - NEW) as u16;
            }
        }
        let area = Rect::new(x, y, width, height);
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
