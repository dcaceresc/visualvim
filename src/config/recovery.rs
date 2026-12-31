//! A locked file belongs to a running editor. Only abandoned copies are offered.
use crate::i18n::tr;
use std::{
    collections::HashMap,
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
};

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
            tr("Sin nombre").into()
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
pub struct Store {
    dir: Option<PathBuf>,
    active: HashMap<u64, CopyFile>,
    pending: Vec<CopyFile>,
}

impl Store {
    pub fn new(root: &Path, enabled: bool) -> Self {
        if std::env::var_os("VISUALVIM_NO_RECOVERY").is_some() {
            return Self::default();
        }
        let dir = super::recovery_dir(root);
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

    pub fn pending_count(&self) -> usize {
        self.pending.len()
    }

    pub fn label(&self) -> Option<&str> {
        self.pending.last().map(|copy| copy.label.as_str())
    }

    pub fn read(&self) -> Option<io::Result<String>> {
        Some(self.pending.last()?.read())
    }

    pub fn discard(&mut self) -> io::Result<()> {
        if let Some(copy) = self.pending.last() {
            fs::remove_file(&copy.path)?;
            self.pending.pop();
        }
        Ok(())
    }

    pub fn defer(&mut self) {
        self.pending.clear();
    }

    pub fn restored(&mut self, id: u64) {
        // Keep the original locked until its replacement is saved or discarded.
        if let Some(copy) = self.pending.pop() {
            self.active.insert(id, copy);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SNAPSHOT: &str = r#"{"version":1,"name":"example","lines":["edited"]}"#;
    #[test]
    fn live_backups_are_exclusive_across_replacements() {
        let dir = tempfile::tempdir().unwrap();
        let mut owner = Store {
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
        let mut next = Store::default();
        next.pending
            .push(CopyFile::abandoned(path.clone()).unwrap());
        assert!(next.read().unwrap().unwrap().contains("changed"));

        assert!(path.exists() && next.pending.len() == 1);
        next.discard().unwrap();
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
