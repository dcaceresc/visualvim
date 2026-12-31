//! Task picker, save confirmation and attach dialog.
use crate::i18n::tr;
use crate::{core::dotnet::runner::Session, ui};
use ratatui::{
    Frame,
    layout::Rect,
    widgets::{Clear, Paragraph},
};

pub const ITEMS: [&str; 15] = [
    "b  Compilar",
    "r  Ejecutar",
    "w  Hot Reload",
    "i  Reiniciar",
    "x  Detener",
    "o  Mostrar u ocultar panel",
    "e  Problema siguiente    F8",
    "d  Depurar o continuar   F5",
    "p  Breakpoint            F9",
    "n  Avanzar               F10",
    "l  Entrar                F11",
    "u  Salir de llamada      Shift+F11",
    "a  Adjuntar a PID",
    "v  Ver salida o variables",
    "m  Problemas",
];

#[derive(Default)]
pub struct TaskDialog {
    pub menu: Option<usize>,
    pub confirm: bool,
    pub popup: Rect,
    pub pid: Option<String>,
    pub filter: Option<String>,
    pub menu_rows: Vec<Option<usize>>,
    pub menu_actions: Vec<usize>,
}

impl TaskDialog {
    pub fn render(&mut self, frame: &mut Frame, session: Session, enabled: [bool; ITEMS.len()]) {
        let area = frame.area();
        if self.menu.is_some() || self.confirm || self.pid.is_some() {
            let mut items = ITEMS.map(tr);
            items[7] = if session.paused {
                tr("d  Continuar             F5")
            } else {
                tr("d  Depurar               F5")
            };
            items[4] = if session.attached() {
                tr("x  Desconectar")
            } else if session.building {
                tr("x  Cancelar")
            } else {
                tr("x  Detener")
            };
            let groups: &[(&str, &[usize])] = &[
                (tr("Compilación y ejecución"), &[0, 1, 2, 3, 4]),
                (tr("Depuración"), &[7, 8, 9, 10, 11, 12]),
                (tr("Paneles y diagnóstico"), &[14, 6, 5, 13]),
            ];
            let mut rows = Vec::new();
            let term = self.filter.as_deref().unwrap_or_default().to_lowercase();
            self.menu_actions.clear();
            for &(group, actions) in groups {
                let mut first = true;
                for &i in actions {
                    if !enabled[i] || !items[i].to_lowercase().contains(&term) {
                        continue;
                    }
                    if first {
                        rows.push((None, group));
                        first = false;
                    }
                    rows.push((Some(i), items[i]));
                    self.menu_actions.push(i);
                }
            }
            if rows.is_empty() {
                rows.push((None, tr("Sin coincidencias")));
            }
            let height = area.height.saturating_sub(1).min(if self.menu.is_none() {
                5
            } else {
                rows.len() as u16 + 2
            });
            let width = area.width.min(50);
            let rect = Rect::new(
                (area.width - width) / 2,
                (area.height - height) / 2,
                width,
                height,
            );
            let title = if self.menu.is_some()
                && let Some(term) = &self.filter
            {
                let prefix = if width >= 30 {
                    tr(" Buscar tarea · ")
                } else {
                    " / "
                };
                ui::input_line(prefix, term, width.saturating_sub(3)) + " "
            } else {
                tr(" Tareas .NET ").into()
            };
            let mut block = ui::popup(&title);
            if self.menu.is_some() {
                block = block.title_bottom(if self.menu_actions.is_empty() {
                    tr(" Esc volver ")
                } else if self.filter.is_some() {
                    tr(" Enter ejecutar · Esc volver ")
                } else if width >= 42 {
                    tr(" / Buscar · Enter ejecutar · Esc volver ")
                } else {
                    tr(" / Buscar · Enter · Esc ")
                });
            }
            self.popup = block.inner(rect);
            frame.render_widget(Clear, rect);
            frame.render_widget(block, rect);
            if let Some(pid) = &self.pid {
                frame.render_widget(
                    Paragraph::new(tr_format!(
                        "PID .NET: {pid}\nEnter adjuntar · Esc cancelar",
                        ".NET PID: {pid}\nEnter attach · Esc cancel"
                    )),
                    self.popup,
                );
            } else if self.confirm {
                let text = tr(
                    "¿Guardar cambios antes de continuar?\ns guardar y continuar · Esc cancelar",
                );
                frame.render_widget(Paragraph::new(text).wrap(Default::default()), self.popup);
            } else {
                if !self.menu_actions.contains(&self.menu.unwrap())
                    && let Some(&i) = self.menu_actions.first()
                {
                    self.menu = Some(i);
                }
                let selected = rows
                    .iter()
                    .position(|(action, _)| *action == self.menu)
                    .unwrap_or(0);
                let first = (selected + 1).saturating_sub(self.popup.height.into());
                self.menu_rows.clear();
                for (i, &(action, text)) in rows
                    .iter()
                    .skip(first)
                    .take(self.popup.height.into())
                    .enumerate()
                {
                    self.menu_rows.push(action);
                    let style = if action.is_none() {
                        if self.menu_actions.is_empty() {
                            ui::theme().secondary
                        } else {
                            ui::theme().section
                        }
                    } else {
                        ui::theme().panel
                    };
                    ui::row(
                        frame,
                        Rect::new(self.popup.x, self.popup.y + i as u16, self.popup.width, 1),
                        text,
                        style,
                        action == self.menu,
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn filtering_rebuilds_click_targets_and_skips_disabled_tasks() {
        let mut term = Terminal::new(TestBackend::new(80, 24)).unwrap();
        let mut dialog = TaskDialog {
            menu: Some(0),
            ..Default::default()
        };
        let mut enabled = [false; ITEMS.len()];
        enabled[1] = true;
        term.draw(|f| dialog.render(f, Session::default(), enabled))
            .unwrap();
        assert_eq!(dialog.menu, Some(1));
        assert_eq!(dialog.menu_rows, [None, Some(1)]);
        dialog.filter = Some("Compilar".into());
        term.draw(|f| dialog.render(f, Session::default(), enabled))
            .unwrap();
        assert!(dialog.menu_actions.is_empty());
        assert_eq!(dialog.menu_rows, [None]);
    }
}
