//! A locked file belongs to a running editor. Only abandoned copies are offered.
use crate::{ui, workspace};
use crossterm::event::{Event, KeyCode as Key, KeyEventKind};
use ratatui::{
    Frame,
    layout::Rect,
    widgets::{Clear, Paragraph},
};
use std::{
    collections::HashMap,
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
};

pub const RESTORE: u64 = 27;

struct CopyFile {
    _lock: File,
    path: PathBuf,
    label: String,
}

impl CopyFile {
    fn read(&self) -> io::Result<String> {
        fs::read_to_string(&self.path)
    }

    // Keep the lock on a separate file so Windows can replace the JSON atomically.
    fn claim(path: PathBuf) -> io::Result<Self> {
        let lock = File::options()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(path.with_extension("lock"))?;
        lock.try_lock().map_err(io::Error::from)?;
        Ok(Self {
            _lock: lock,
            path,
            label: String::new(),
        })
    }

    fn abandoned(path: PathBuf) -> Option<Self> {
        if path.extension()? != "json" || path.is_symlink() || !path.is_file() {
            return None;
        }
        let mut copy = Self::claim(path).ok()?;
        let raw = copy.read().ok()?;
        let data: serde_json_lenient::Value = serde_json_lenient::from_str(&raw).ok()?;
        if data["version"] != 1 || !data["lines"].as_array()?.iter().all(|l| l.is_string()) {
            return None;
        }
        let name = data["name"].as_str()?;
        copy.label = if name.is_empty() {
            "Sin nombre".into()
        } else {
            name.replace(char::is_control, " ")
        };
        Some(copy)
    }
}

impl Drop for CopyFile {
    fn drop(&mut self) {
        if !self.path.exists() {
            let _ = fs::remove_file(self.path.with_extension("lock"));
        }
    }
}

#[derive(Default)]
pub struct Recovery {
    dir: Option<PathBuf>,
    active: HashMap<u64, CopyFile>,
    pending: Vec<CopyFile>,
    pub ready: bool,
    confirming: bool,
    waiting: bool,
    error: bool,
}

impl Recovery {
    pub fn new(root: &Path, enabled: bool) -> Self {
        if std::env::var_os("VISUALVIM_NO_RECOVERY").is_some() {
            return Self::default();
        }
        let dir = workspace::state_path(root).and_then(|p| {
            Some(
                workspace::state_root()?
                    .join("recovery")
                    .join(p.file_stem()?),
            )
        });
        if !enabled {
            return Self {
                dir,
                ..Self::default()
            };
        }
        let mut pending: Vec<_> = dir
            .as_ref()
            .and_then(|p| fs::read_dir(p).ok())
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| CopyFile::abandoned(e.path()))
            .collect();
        pending.sort_by_key(|c| fs::metadata(&c.path).and_then(|m| m.modified()).ok());
        Self {
            dir,
            pending,
            ..Self::default()
        }
    }

    pub fn update(&mut self, id: u64, raw: Option<&str>) -> io::Result<()> {
        let Some(dir) = &self.dir else { return Ok(()) };
        let Some(raw) = raw else {
            if let Some(old) = self.active.get(&id) {
                fs::remove_file(&old.path)?;
                self.active.remove(&id);
            }
            return Ok(());
        };
        fs::create_dir_all(dir)?;
        let mut temp = tempfile::Builder::new()
            .prefix("vv-")
            .suffix(".tmp")
            .tempfile_in(dir)?;
        temp.write_all(raw.as_bytes())?;
        temp.as_file().sync_data()?;
        let temp = temp.into_temp_path();
        if let Some(copy) = self.active.get(&id) {
            temp.persist(&copy.path)?;
        } else {
            let copy = CopyFile::claim(temp.with_extension("json"))?;
            temp.persist_noclobber(&copy.path)?;
            self.active.insert(id, copy);
        }
        Ok(())
    }

    pub fn clean(&mut self) -> io::Result<()> {
        for id in self.active.keys().copied().collect::<Vec<_>>() {
            self.update(id, None)?;
        }
        Ok(())
    }

    pub fn open(&self) -> bool {
        self.ready && !self.pending.is_empty()
    }

    pub fn restored(&mut self, buf: Option<u64>) {
        self.waiting = false;
        self.error = buf.is_none();
        if let Some(id) = buf
            && let Some(copy) = self.pending.pop()
        {
            // Keep the original backup locked until this new buffer is saved or discarded.
            self.active.insert(id, copy);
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
                if fs::remove_file(&self.pending.last()?.path).is_ok() {
                    self.pending.pop();
                } else {
                    self.error = true;
                }
                self.confirming = false;
            }
            (true, _) => self.confirming = false,
            (_, Key::Char('d')) => self.confirming = true,
            (_, Key::Esc) => self.pending.clear(),
            (_, Key::Enter | Key::Char('r')) => match self.pending.last_mut()?.read() {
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
        let block = ui::popup(" Recuperación de documentos ");
        let inner = block.inner(rect);
        frame.render_widget(Clear, rect);
        frame.render_widget(block, rect);
        let label = &self.pending.last().unwrap().label;
        let note = if self.error {
            " Error de recuperación. Se conserva la copia."
        } else {
            " Se abrirá una copia nueva. Guarda con :saveas"
        };
        let keys = if self.confirming {
            " ¿Eliminar esta copia?  s Sí   Esc Cancelar"
        } else {
            " Enter Recuperar   d Descartar   Esc Más tarde"
        };
        let rows = [
            format!(
                " Cambios sin guardar · Copias pendientes: {}",
                self.pending.len()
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

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyEvent, KeyModifiers};

    const SNAPSHOT: &str = r#"{"version":1,"name":"example","lines":["edited"]}"#;
    fn key(c: char) -> Event {
        Event::Key(KeyEvent::new(Key::Char(c), KeyModifiers::NONE))
    }

    #[test]
    fn live_backups_are_exclusive_across_replacements() {
        let dir = tempfile::tempdir().unwrap();
        let mut owner = Recovery {
            dir: Some(dir.path().to_owned()),
            ..Default::default()
        };
        owner.update(1, Some(SNAPSHOT)).unwrap();
        let path = owner.active[&1].path.clone();
        assert!(CopyFile::abandoned(path.clone()).is_none());
        owner
            .update(1, Some(&SNAPSHOT.replace("edited", "changed")))
            .unwrap();
        assert!(CopyFile::abandoned(path.clone()).is_none());
        drop(owner);
        let mut next = Recovery::default();
        next.pending
            .push(CopyFile::abandoned(path.clone()).unwrap());
        assert!(next.handle(key('r')).unwrap().contains("changed"));
        next.restored(None);
        assert!(path.exists() && next.pending.len() == 1);
        next.handle(key('d'));
        assert!(path.exists());
        next.handle(key('s'));
        assert!(!path.exists());
    }

    #[test]
    fn malformed_backups_are_preserved_and_not_offered() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("damaged.json");
        fs::write(&path, "{bad").unwrap();
        assert!(CopyFile::abandoned(path.clone()).is_none());
        assert_eq!(fs::read_to_string(path).unwrap(), "{bad");
    }
}
