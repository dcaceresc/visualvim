//! Recovery dialog. The store owns snapshots and their locks.
use crate::config::recovery::Store;
use crate::i18n::tr;
use crate::ui;
use crossterm::event::{Event, KeyCode as Key, KeyEventKind};
use ratatui::{
    Frame,
    layout::Rect,
    widgets::{Clear, Paragraph},
};
pub const RESTORE: u64 = 27;

#[derive(Default)]
pub struct Recovery {
    pub store: Store,
    pub ready: bool,
    confirming: bool,
    waiting: bool,
    error: bool,
}

impl Recovery {
    pub fn new(root: &std::path::Path, enabled: bool) -> Self {
        Self {
            store: Store::new(root, enabled),
            ..Self::default()
        }
    }

    pub fn open(&self) -> bool {
        self.ready && self.store.pending_count() > 0
    }

    pub fn restored(&mut self, buf: Option<u64>) {
        self.waiting = false;
        self.error = buf.is_none();
        if let Some(id) = buf {
            self.store.restored(id);
        }
    }

    pub fn handle(&mut self, event: Event) -> Option<String> {
        let Event::Key(key) = event else {
            return None;
        };
        if self.waiting || key.kind != KeyEventKind::Press || !key.modifiers.is_empty() {
            return None;
        }
        self.error = false;
        match (self.confirming, key.code) {
            (true, Key::Char('s')) => {
                self.error = self.store.discard().is_err();
                self.confirming = false;
            }
            (true, _) => self.confirming = false,
            (_, Key::Char('d')) => self.confirming = true,
            (_, Key::Esc) => self.store.defer(),
            (_, Key::Enter | Key::Char('r')) => match self.store.read()? {
                Ok(raw) => {
                    self.waiting = true;
                    return Some(raw);
                }
                Err(_) => self.error = true,
            },
            _ => {}
        }
        None
    }

    pub fn render(&self, frame: &mut Frame) {
        if !self.open() {
            return;
        }
        let area = frame.area();
        let w = area.width.min(74);
        let h = area.height.min(7);
        let rect = Rect::new((area.width - w) / 2, (area.height - h) / 2, w, h);
        let block = ui::popup(tr(" Recuperación de documentos "));
        let inner = block.inner(rect);
        frame.render_widget(Clear, rect);
        frame.render_widget(block, rect);
        let label = self.store.label().unwrap();
        let note = if self.error {
            tr(" Error de recuperación. Se conserva la copia.")
        } else {
            tr(" Se abrirá una copia nueva. Guarda con :saveas")
        };
        let keys = if self.confirming {
            tr(" ¿Eliminar esta copia?  s Sí   Esc Cancelar")
        } else {
            tr(" Enter Recuperar   d Descartar   Esc Más tarde")
        };
        let rows = [
            tr_format!(
                " Cambios sin guardar · Copias pendientes: {}",
                " Unsaved changes · Pending backups: {}",
                self.store.pending_count()
            ),
            ui::middle(label, inner.width.saturating_sub(2) as usize),
            note.into(),
            String::new(),
            keys.into(),
        ];
        for (i, text) in rows.iter().enumerate().take(inner.height as usize) {
            let row = Rect::new(inner.x, inner.y + i as u16, inner.width, 1);
            if i == 1 {
                ui::row(frame, row, text, ui::theme().panel, true);
            } else {
                frame.render_widget(
                    Paragraph::new(text.as_str()).style(if i == 4 {
                        ui::theme().section
                    } else {
                        ui::theme().panel
                    }),
                    row,
                );
            }
        }
    }
}
