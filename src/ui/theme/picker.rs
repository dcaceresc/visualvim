use super::{CURRENT, Choice, active};
use crate::i18n::tr;
use crate::{
    config,
    ui::bars::Hit,
    ui::{self, Focus},
};
use crossterm::event::{Event, KeyCode as Key, KeyEventKind, KeyModifiers};
use ratatui::{
    Frame,
    layout::Rect,
    widgets::{Clear, Paragraph},
};
use std::{fs, io, path::Path};

const OPTIONS: [(Choice, &str, &str); 5] = [
    (Choice::Tui, "studio-tui", "Visual Studio TUI"),
    (Choice::Light, "light", "Claro"),
    (Choice::HighContrast, "high-contrast", "Alto contraste"),
    (Choice::Dark, "dark", "VisualVim oscuro"),
    (
        Choice::VisualStudio,
        "visual-studio",
        "Visual Studio oscuro",
    ),
];

fn read(root: &Path) -> Choice {
    let saved = fs::read_to_string(root.join("theme")).unwrap_or_default();
    OPTIONS
        .iter()
        .find(|(_, id, _)| *id == saved.trim())
        .map_or(Choice::Tui, |o| o.0)
}

fn save(root: &Path, choice: Choice) -> io::Result<()> {
    fs::create_dir_all(root)?;
    fs::write(root.join("theme"), OPTIONS[choice as usize].1)
}

#[derive(Default)]
pub struct Picker {
    original: Option<Choice>,
    controls: Vec<(Rect, Hit)>,
}

impl Picker {
    pub fn current() -> usize {
        CURRENT.get() as usize
    }
    pub fn names() -> [&'static str; OPTIONS.len()] {
        OPTIONS.map(|o| tr(o.2))
    }

    pub fn choose(index: usize, warning: &mut Option<String>) {
        let choice = OPTIONS[index].0;
        CURRENT.set(choice);
        let result = config::state_root()
            .ok_or_else(|| io::Error::other(tr("sin carpeta de preferencias")))
            .and_then(|root| save(&root, choice));
        if let Err(err) = result {
            *warning = Some(tr_format!(
                "Tema aplicado solo en esta sesión · {err}",
                "Theme applied for this session only · {err}"
            ));
        }
    }

    pub fn restore() {
        if let Some(root) = config::state_root() {
            CURRENT.set(read(&root));
        }
    }

    pub fn is_open(&self) -> bool {
        self.original.is_some()
    }

    pub fn controls(&self) -> impl Iterator<Item = (Rect, Hit)> + '_ {
        self.controls.iter().copied()
    }

    // None passes through. A consumed event only needs an RPC when the preview changes.
    pub fn handle(
        &mut self,
        event: &Event,
        hit: Option<Hit>,
        focus: Focus,
        warning: &mut Option<String>,
    ) -> Option<bool> {
        let key = match event {
            Event::Key(k) if k.kind != KeyEventKind::Release => Some(k.code),
            _ => None,
        };
        let toggle = matches!(event, Event::Key(k) if key == Some(Key::Char('t')) && k.modifiers == KeyModifiers::ALT);
        let before = CURRENT.get();
        let Some(original) = self.original else {
            if !toggle || focus.modal() {
                return None;
            }
            self.original = Some(before);
            return Some(false);
        };
        let index = before as usize;
        let count = OPTIONS.len();
        let chosen = match hit {
            Some(Hit::Theme(i)) => Some(OPTIONS[i].0),
            _ if key == Some(Key::Enter) => Some(before),
            _ => None,
        };
        if let Some(choice) = chosen {
            Self::choose(choice as usize, warning);
            self.original = None;
        } else if toggle || key == Some(Key::Esc) {
            CURRENT.set(original);
            self.original = None;
        } else {
            match key {
                Some(Key::Down | Key::Char('j')) => CURRENT.set(OPTIONS[(index + 1) % count].0),
                Some(Key::Up | Key::Char('k')) => {
                    CURRENT.set(OPTIONS[(index + count - 1) % count].0)
                }
                _ => {}
            }
        }
        Some(before != CURRENT.get())
    }

    pub fn render(&mut self, f: &mut Frame) {
        self.controls.clear();
        let Some(original) = self.original else {
            return;
        };
        let area = f.area();
        let w = area.width.min(48);
        let count = OPTIONS.len() as u16;
        let h = area.height.saturating_sub(1).min(count + 3);
        let rect = Rect::new((area.width - w) / 2, (area.height - h) / 2, w, h);
        let footer = if w >= 43 {
            tr(" ↑ ↓ Probar · Enter guardar · Esc cancelar ")
        } else {
            tr(" Enter guardar · Esc ")
        };
        let block = ui::popup(tr(" Tema de color ")).title_bottom(footer);
        let inner = block.inner(rect);
        f.render_widget(Clear, rect);
        f.render_widget(block, rect);
        let selected = CURRENT.get() as usize;
        let first = (selected + 1).saturating_sub(inner.height as usize);
        for (i, &(choice, _, label)) in OPTIONS
            .iter()
            .enumerate()
            .skip(first)
            .take(inner.height as usize)
        {
            let row = Rect::new(inner.x, inner.y + (i - first) as u16, inner.width, 1);
            let mark = if choice == original { "•" } else { " " };
            ui::row(
                f,
                row,
                &format!("{mark} {}", tr(label)),
                active().panel,
                i == selected,
            );
            self.controls.push((row, Hit::Theme(i)));
        }
        if inner.height > count {
            let note = if active().monochrome {
                tr(" NO_COLOR activo · colores ocultos")
            } else {
                tr(" • Tema anterior")
            };
            f.render_widget(
                Paragraph::new(note).style(active().secondary),
                Rect::new(inner.x, inner.y + count, inner.width, 1),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyEvent;
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn missing_or_unknown_theme_uses_visual_studio_and_preserves_project_preferences() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("prefs");
        assert_eq!(read(&root), Choice::Tui);
        for (choice, _, _) in OPTIONS {
            save(&root, choice).unwrap();
            assert_eq!(read(&root), choice);
        }
        fs::write(root.join("theme"), "unknown").unwrap();
        assert_eq!(read(&root), Choice::Tui);
        assert!(!root.join("selections").exists());
        assert!(save(&root.join("theme"), Choice::Dark).is_err());
    }

    #[test]
    fn preview_wraps_and_escape_restores_original() {
        let mut picker = Picker::default();
        let key = |code, mods| Event::Key(KeyEvent::new(code, mods));
        let toggle = key(Key::Char('t'), KeyModifiers::ALT);
        let mut warning = None;
        assert_eq!(
            picker.handle(&toggle, None, Focus::Search, &mut warning),
            None
        );
        assert_eq!(
            picker.handle(&toggle, None, Focus::Editor, &mut warning),
            Some(false)
        );
        for (code, choice) in [
            (Key::Up, Choice::VisualStudio),
            (Key::Down, Choice::Tui),
            (Key::Down, Choice::Light),
            (Key::Esc, Choice::Tui),
        ] {
            assert_eq!(
                picker.handle(
                    &key(code, KeyModifiers::NONE),
                    None,
                    Focus::Editor,
                    &mut warning
                ),
                Some(true)
            );
            assert_eq!(CURRENT.get(), choice);
        }
        assert!(!picker.is_open());
        assert!(warning.is_none());
    }

    #[test]
    fn selector_rows_fit_above_status_bar() {
        let mut picker = Picker {
            original: Some(Choice::Tui),
            ..Default::default()
        };
        for (w, h) in [(1, 1), (20, 4), (32, 6), (80, 24), (140, 40)] {
            let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
            t.draw(|f| picker.render(f)).unwrap();
            assert_eq!(picker.controls.len(), h.saturating_sub(3).min(5) as usize);
            for (row, _) in picker.controls() {
                assert!(row.right() <= w && row.bottom() < h);
            }
        }
    }
}
