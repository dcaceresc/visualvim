use crate::{bars::Hit, theme::Picker, ui, workspace};
use crossterm::event::{Event, KeyCode as Key, KeyEventKind, KeyModifiers as Mods, MouseEventKind};
use ratatui::{
    Frame,
    layout::Rect,
    widgets::{Clear, Paragraph},
};
use serde_json_lenient::{Value, json};
use std::io;

const CATEGORIES: [&str; 4] = ["Editor", "Apariencia", "Recuperación", "Espacio de trabajo"];
const SECONDS: [u64; 5] = [1, 3, 5, 10, 30];

struct Setting {
    category: usize,
    key: &'static str,
    label: &'static str,
    note: &'static str,
    default: bool,
}
const fn option(
    category: usize,
    key: &'static str,
    label: &'static str,
    note: &'static str,
    default: bool,
) -> Setting {
    Setting {
        category,
        key,
        label,
        note,
        default,
    }
}
const ITEMS: &[Setting] = &[
    option(
        0,
        "number",
        "Números de línea",
        "Muestra el número de cada línea en el margen.",
        true,
    ),
    option(
        0,
        "relativenumber",
        "Números relativos",
        "Muestra la distancia a la línea del cursor.",
        false,
    ),
    option(
        0,
        "wrap",
        "Ajustar líneas largas",
        "Ajusta el texto al ancho de la ventana.",
        true,
    ),
    option(
        0,
        "list",
        "Caracteres invisibles",
        "Muestra tabulaciones y espacios finales.",
        false,
    ),
    option(
        0,
        "navigation",
        "Barra de navegación C#",
        "Muestra el tipo y el miembro del cursor.",
        true,
    ),
    option(
        0,
        "codemap",
        "Mapa de código",
        "Muestra la posición, los diagnósticos y los puntos de interrupción.",
        true,
    ),
    option(
        1,
        "theme",
        "Tema de color",
        "El selector rápido Alt+T usa el mismo tema.",
        false,
    ),
    option(
        1,
        "cursorline",
        "Resaltar línea activa",
        "Destaca la línea o su número según el tema.",
        true,
    ),
    option(
        2,
        "recovery",
        "Copias automáticas",
        "Guarda copias locales sin cifrar.",
        true,
    ),
    option(
        2,
        "interval",
        "Intervalo de copia",
        "Solo se copian los documentos modificados.",
        false,
    ),
    option(
        3,
        "session",
        "Restaurar sesión",
        "Recupera pestañas, grupos y cursores.",
        true,
    ),
    option(
        3,
        "panels",
        "Recordar paneles",
        "Recuerda si el explorador estaba visible.",
        true,
    ),
];

fn normalized(data: &Value) -> Value {
    let mut result = json!({});
    for item in ITEMS {
        let key = item.key;
        result[key] = match key {
            "theme" => continue,
            "interval" => data[key]
                .as_u64()
                .filter(|s| SECONDS.contains(s))
                .unwrap_or(1)
                .into(),
            _ => data[key].as_bool().unwrap_or(item.default).into(),
        };
    }
    result
}

pub fn load() -> Value {
    let path = workspace::state_root().map(|root| root.join("settings.json"));
    normalized(&workspace::read_state(path.as_deref()))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Open,
    Category(usize),
    Change(usize),
    Defaults,
    Save,
    Cancel,
}

#[derive(Default)]
pub struct Dialog {
    draft: Value,
    theme: usize,
    category: usize,
    query: String,
    index: usize,
    controls: Vec<(Rect, Hit)>,
}

impl Dialog {
    pub fn open(&self) -> bool {
        !self.draft.is_null()
    }
    pub fn controls(&self) -> impl Iterator<Item = (Rect, Hit)> + '_ {
        self.controls.iter().copied()
    }

    fn rows(&self) -> Vec<usize> {
        let term = ui::fold(self.query.trim());
        ITEMS
            .iter()
            .enumerate()
            .filter(|(_, item)| {
                if term.is_empty() {
                    item.category == self.category
                } else {
                    ui::fold(&format!("{} {}", CATEGORIES[item.category], item.label))
                        .contains(&term)
                }
            })
            .map(|(i, _)| i)
            .collect()
    }

    fn change(&mut self, i: usize, forward: bool) {
        let cycle = |n: usize, count: usize| (n + if forward { 1 } else { count - 1 }) % count;
        let key = ITEMS[i].key;
        match key {
            "theme" => self.theme = cycle(self.theme, Picker::names().len()),
            "interval" => {
                let pos = SECONDS
                    .iter()
                    .position(|s| self.draft[key] == *s)
                    .unwrap_or(0);
                self.draft[key] = SECONDS[cycle(pos, SECONDS.len())].into();
            }
            _ => self.draft[key] = (self.draft[key] != true).into(),
        }
    }

    pub fn handle(
        &mut self,
        event: &Event,
        hit: Option<Hit>,
        prefs: &mut Value,
        warning: &mut Option<String>,
    ) -> bool {
        let rows = self.rows();
        let mut action = match hit {
            Some(Hit::Options(a)) => Some(a),
            _ => None,
        };
        if action.is_none() {
            let key = match event {
                Event::Key(k) if k.kind != KeyEventKind::Release => k.code,
                Event::Paste(text) => {
                    let remaining = 128_usize.saturating_sub(self.query.chars().count());
                    self.query
                        .extend(text.chars().filter(|c| !c.is_control()).take(remaining));
                    self.index = 0;
                    return false;
                }
                Event::Mouse(m) if m.kind == MouseEventKind::ScrollDown => Key::Down,
                Event::Mouse(m) if m.kind == MouseEventKind::ScrollUp => Key::Up,
                _ => return false,
            };
            match key {
                Key::Esc => action = Some(Action::Cancel),
                Key::Enter => action = Some(Action::Save),
                Key::F(5) => action = Some(Action::Defaults),
                Key::Tab | Key::BackTab => {
                    action = Some(Action::Category(
                        (rows
                            .get(self.index)
                            .map_or(self.category, |i| ITEMS[*i].category)
                            + if key == Key::Tab {
                                1
                            } else {
                                CATEGORIES.len() - 1
                            })
                            % CATEGORIES.len(),
                    ))
                }
                Key::Up => self.index = self.index.saturating_sub(1),
                Key::Down => self.index = (self.index + 1).min(rows.len().saturating_sub(1)),
                Key::Left | Key::Right => {
                    if let Some(&i) = rows.get(self.index) {
                        self.change(i, key != Key::Left);
                    }
                }
                Key::Backspace => {
                    self.query.pop();
                    self.index = 0;
                }
                Key::Char(c)
                    if matches!(event,Event::Key(k) if !k.modifiers.intersects(Mods::ALT|Mods::CONTROL))
                        && !c.is_control()
                        && self.query.chars().count() < 128 =>
                {
                    self.query.push(c);
                    self.index = 0;
                }
                _ => {}
            }
        }
        match action {
            Some(Action::Open) => {
                *self = Self {
                    draft: prefs.clone(),
                    theme: Picker::current(),
                    ..Self::default()
                }
            }
            Some(Action::Category(i)) => {
                self.category = i;
                self.index = 0;
                self.query.clear();
            }
            Some(Action::Change(i)) => {
                if let Some(pos) = rows.iter().position(|n| *n == i) {
                    self.index = pos;
                    self.change(i, true);
                }
            }
            Some(Action::Defaults) => {
                self.draft = normalized(&Value::Null);
                self.theme = 0;
            }
            Some(Action::Cancel) => *self = Self::default(),
            Some(Action::Save) => {
                let result = workspace::state_root()
                    .ok_or_else(|| io::Error::other("sin carpeta de preferencias"))
                    .and_then(|root| workspace::save(&root.join("settings.json"), &self.draft));
                if let Err(e) = result {
                    *warning = Some(format!("Error al guardar opciones · {e}"));
                    return false;
                }
                *warning = None;
                if self.theme != Picker::current() {
                    Picker::choose(self.theme, warning);
                }
                *prefs = std::mem::take(&mut self.draft);
                return true;
            }
            None => {}
        }
        false
    }

    fn value(&self, key: &str) -> String {
        match key {
            "theme" => Picker::names()[self.theme].into(),
            "interval" => format!("{} s", self.draft[key]),
            _ if self.draft[key] == true => "[x] Sí".into(),
            _ => "[ ] No".into(),
        }
    }

    pub fn render(&mut self, f: &mut Frame) {
        self.controls.clear();
        if !self.open() {
            return;
        }
        let a = f.area();
        let w = a.width.min(96);
        let h = a.height.saturating_sub(1).min(13);
        if w < 12 || h < 5 {
            return;
        }
        let area = Rect::new((a.width - w) / 2, (a.height - h) / 2, w, h);
        let block =
            ui::popup(" Opciones ").title_bottom(" Tab Categoría · ↑ ↓ Elegir · ← → Cambiar ");
        let r = block.inner(area);
        let t = ui::theme();
        f.render_widget(Clear, area);
        f.render_widget(block, area);
        let line = |y| Rect::new(r.x, y, r.width, 1);
        let search = ui::input_line(" Buscar opciones  ", &self.query, r.width);
        f.render_widget(Paragraph::new(search).style(t.bar), line(r.y));
        let rows = self.rows();
        let current = rows.get(self.index).map(|i| &ITEMS[*i]);
        let cat = current.map_or(self.category, |i| i.category);
        let side = if w >= 74 { 22 } else { 0 };
        let top = r.y + 1;
        let footer = r.bottom() - 1;
        let note = footer.saturating_sub(1);
        let count = note.saturating_sub(top + 1) as usize;
        if side > 0 {
            for (i, label) in CATEGORIES.iter().enumerate().take(count + 1) {
                let rect = Rect::new(r.x, top + i as u16, side - 1, 1);
                ui::list_row(f, rect, label, t.panel, i == cat, false);
                self.controls
                    .push((rect, Hit::Options(Action::Category(i))));
            }
            for y in top..note {
                f.render_widget(
                    Paragraph::new("│").style(t.secondary),
                    Rect::new(r.x + side - 1, y, 1, 1),
                );
            }
        }
        let body = |y| Rect::new(r.x + side, y, r.width - side, 1);
        let title = if self.query.is_empty() {
            format!(" {} ", CATEGORIES[cat])
        } else {
            format!(" {} · Resultados: {}", CATEGORIES[cat], rows.len())
        };
        f.render_widget(Paragraph::new(title).style(t.section), body(top));
        let first = (self.index + 1).saturating_sub(count);
        for (j, &i) in rows.iter().skip(first).take(count).enumerate() {
            let item = &ITEMS[i];
            let rect = body(top + 1 + j as u16);
            let v = self.value(item.key);
            let space = usize::from(rect.width).saturating_sub(v.chars().count() + 4);
            let label = ui::middle(item.label, space);
            ui::row(
                f,
                rect,
                &format!("{label:<space$} {v}"),
                t.panel,
                first + j == self.index,
            );
            self.controls.push((rect, Hit::Options(Action::Change(i))));
        }
        if let Some(item) = current {
            let info = match item.key {
                "recovery" if std::env::var_os("VISUALVIM_NO_RECOVERY").is_some() => {
                    "Desactivado por VISUALVIM_NO_RECOVERY"
                }
                "session" if std::env::var_os("VISUALVIM_NO_SESSION").is_some() => {
                    "Desactivado por VISUALVIM_NO_SESSION"
                }
                _ => item.note,
            };
            f.render_widget(
                Paragraph::new(format!(
                    " {}",
                    ui::middle(info, r.width.saturating_sub(2) as usize)
                ))
                .style(t.secondary),
                line(note),
            );
        } else {
            f.render_widget(
                Paragraph::new(" Sin coincidencias").style(t.secondary),
                body(top + 1),
            );
        }
        let mut x = r.x;
        for (label, action) in [
            (" F5 Restablecer ", Action::Defaults),
            (" Enter Aceptar ", Action::Save),
            (" Esc Cancelar ", Action::Cancel),
        ] {
            let width = (label.len() as u16).min(r.right().saturating_sub(x));
            if width == 0 {
                break;
            }
            let rect = Rect::new(x, footer, width, 1);
            f.render_widget(
                Paragraph::new(label).style(if action == Action::Save {
                    t.selected
                } else {
                    t.bar
                }),
                rect,
            );
            self.controls.push((rect, Hit::Options(action)));
            x += width + 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn malformed_preferences_revert_individually() {
        let data = normalized(&json!({"interval":0,"session":"yes","wrap":false,"extra":3}));
        assert_eq!(data["interval"], 1);
        assert_eq!(data["session"], true);
        assert_eq!(data["wrap"], false);
        assert!(data.get("extra").is_none());
    }

    #[test]
    fn search_ignores_accents_and_clamps_navigation() {
        let mut dialog = Dialog {
            draft: normalized(&Value::Null),
            query: "numeros de linea".into(),
            ..Dialog::default()
        };
        assert_eq!(dialog.rows(), vec![0]);
        dialog.query = "recuperacion".into();
        assert_eq!(dialog.rows().len(), 2);
        let row = *dialog.rows().last().unwrap();
        dialog.change(row, false);
        assert_eq!(dialog.draft["interval"], 30);
        dialog.change(row, true);
        assert_eq!(dialog.draft["interval"], 1);
    }

    #[test]
    fn options_fit_and_leave_the_status_bar_free() {
        let mut dialog = Dialog {
            draft: normalized(&Value::Null),
            ..Dialog::default()
        };
        for (w, h) in [(1, 1), (24, 8), (52, 12), (80, 24), (145, 45)] {
            let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
            t.draw(|f| dialog.render(f)).unwrap();
            for (rect, _) in dialog.controls() {
                assert!(rect.right() <= w && rect.bottom() < h);
            }
        }
    }
}
