//! Import only Rust-owned state, even if the old Neovim profile already exists.
use super::{APP_NAME, base_dir};
use std::{
    env,
    fs::{self, File, TryLockError},
    io,
    path::Path,
};

pub fn migrate() -> io::Result<()> {
    let Some(base) = base_dir() else {
        return Ok(());
    };
    import(
        &base,
        env::var_os("VISUALVIM_NO_SESSION").is_none(),
        env::var_os("VISUALVIM_NO_RECOVERY").is_none(),
    )
}

fn directory(path: &Path) -> io::Result<bool> {
    match path.symlink_metadata() {
        Ok(m) if m.is_dir() => Ok(true),
        Ok(_) => Err(io::Error::other(tr_format!(
            "Directorio no válido: {}",
            "Invalid directory: {}",
            path.display()
        ))),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

fn ensure_dir(path: &Path) -> io::Result<()> {
    if !directory(path)? {
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
        builder.recursive(true).create(path)?;
    }
    Ok(())
}

fn copy_new(src: &Path, dest: &Path) -> io::Result<()> {
    if !src.try_exists()? || !src.symlink_metadata()?.is_file() || dest.try_exists()? {
        return Ok(());
    }
    let parent = dest.parent().unwrap();
    ensure_dir(parent)?;
    let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
    io::copy(&mut File::open(src)?, &mut tmp)?;
    tmp.as_file().sync_all()?;
    match tmp.persist_noclobber(dest) {
        Ok(_) => Ok(()),
        Err(e) if e.error.kind() == io::ErrorKind::AlreadyExists => Ok(()),
        Err(e) => Err(e.error),
    }
}

fn once(root: &Path, group: &str, migrate: impl FnOnce() -> io::Result<()>) -> io::Result<()> {
    let marker = root.join(format!(".migrated-poc-{group}"));
    if !marker.try_exists()? {
        migrate()?;
        File::create_new(marker)?;
    }
    Ok(())
}

fn copy_json(src: &Path, dest: &Path) -> io::Result<()> {
    if !directory(src)? {
        return Ok(());
    }
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        if entry.file_type()?.is_file() && entry.path().extension().is_some_and(|e| e == "json") {
            copy_new(&entry.path(), &dest.join(entry.file_name()))?;
        }
    }
    Ok(())
}

fn drafts(old: &Path, dest: &Path) -> io::Result<()> {
    if !directory(old)? {
        return Ok(());
    }
    ensure_dir(dest)?;
    for project in fs::read_dir(old)? {
        let project = project?;
        if !project.file_type()?.is_dir() {
            continue;
        }
        let target = dest.join(project.file_name());
        for entry in fs::read_dir(project.path())? {
            let entry = entry?;
            let path = entry.path();
            if !entry.file_type()?.is_file() || path.extension().is_none_or(|e| e != "json") {
                continue;
            }
            // A live prototype locks the sidecar, not the replaceable JSON.
            let lock = path.with_extension("lock");
            let _guard = if lock.try_exists()? {
                if !lock.symlink_metadata()?.is_file() {
                    continue;
                }
                let file = File::open(lock)?;
                match file.try_lock() {
                    Ok(()) => Some(file),
                    Err(TryLockError::WouldBlock) => continue,
                    Err(TryLockError::Error(e)) => return Err(e),
                }
            } else {
                None
            };
            // Track drafts separately: retry live ones without resurrecting discarded copies.
            ensure_dir(&target)?;
            let Some(id) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            once(&target, id, || {
                copy_new(&path, &target.join(entry.file_name()))
            })?;
        }
    }
    Ok(())
}

fn import(base: &Path, sessions: bool, recovery: bool) -> io::Result<()> {
    let old = base.join("visualvim-poc");
    if !directory(&old)? {
        return Ok(());
    }
    let dest = base.join(APP_NAME);
    ensure_dir(&dest)?;
    let lock = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(dest.join(".migration.lock"))?;
    lock.lock()?;
    once(&dest, "preferences", || {
        for name in ["theme", "layout.json", "settings.json"] {
            copy_new(&old.join(name), &dest.join(name))?;
        }
        copy_json(&old.join("selections"), &dest.join("selections"))
    })?;
    let prefs = super::read_state(Some(&dest.join("settings.json")));
    if sessions && prefs["session"] != false {
        once(&dest, "sessions", || {
            copy_json(&old.join("sessions"), &dest.join("sessions"))
        })?;
    }
    if recovery && prefs["recovery"] != false {
        drafts(&old.join("recovery"), &dest.join("recovery"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_existing_state_and_leaves_the_old_profile_alone() -> io::Result<()> {
        let root = tempfile::tempdir()?;
        let base = root.path();
        let old = base.join("visualvim-poc");
        let dest = base.join("visualvim");
        fs::create_dir_all(old.join("selections"))?;
        fs::create_dir_all(old.join("sessions"))?;
        fs::create_dir_all(dest.join("sessions"))?;
        fs::write(old.join("theme"), "light")?;
        fs::write(old.join("layout.json"), r#"{"tree":3100}"#)?;
        fs::write(old.join("settings.json"), r#"{"interval":5}"#)?;
        fs::write(old.join("selections/key.json"), "selection")?;
        fs::write(old.join("sessions/key.json"), "old")?;
        fs::write(old.join("nvim.log"), "skip")?;
        fs::write(old.join("sessions/cache.tmp"), "skip")?;
        fs::write(dest.join("lazy-lock.json"), "profile")?;
        fs::write(dest.join("sessions/key.json"), "current")?;
        fs::write(dest.join("theme"), "dark")?;
        import(base, true, true)?;
        assert_eq!(fs::read_to_string(dest.join("theme"))?, "dark");
        assert_eq!(
            fs::read_to_string(dest.join("sessions/key.json"))?,
            "current"
        );
        assert_eq!(fs::read_to_string(dest.join("lazy-lock.json"))?, "profile");
        for name in ["layout.json", "settings.json", "selections/key.json"] {
            assert_eq!(fs::read(old.join(name))?, fs::read(dest.join(name))?);
        }
        assert!(!dest.join("nvim.log").exists());
        assert!(!dest.join("sessions/cache.tmp").exists());
        assert_eq!(fs::read_to_string(old.join("theme"))?, "light");
        Ok(())
    }

    #[test]
    fn disabled_imports_wait_until_enabled() -> io::Result<()> {
        let root = tempfile::tempdir()?;
        let base = root.path();
        let old = base.join("visualvim-poc");
        let dest = base.join(APP_NAME);
        fs::create_dir_all(old.join("recovery/key"))?;
        fs::create_dir_all(old.join("sessions"))?;
        fs::write(old.join("sessions/key.json"), "session")?;
        fs::write(old.join("recovery/key/a.json"), "draft")?;
        import(base, false, false)?;
        assert!(!dest.join("sessions").exists());
        assert!(!dest.join("recovery").exists());
        fs::write(
            dest.join("settings.json"),
            r#"{"session":false,"recovery":false}"#,
        )?;
        import(base, true, true)?;
        assert!(!dest.join("sessions").exists());
        assert!(!dest.join("recovery").exists());
        fs::write(dest.join("settings.json"), "{}")?;
        import(base, true, true)?;
        assert_eq!(
            fs::read_to_string(dest.join("sessions/key.json"))?,
            "session"
        );
        assert_eq!(
            fs::read_to_string(dest.join("recovery/key/a.json"))?,
            "draft"
        );
        Ok(())
    }

    #[test]
    fn retries_active_drafts_without_reimporting_discarded_ones() -> io::Result<()> {
        let root = tempfile::tempdir()?;
        let base = root.path();
        let old = base.join("visualvim-poc/recovery/key");
        let dest = base.join("visualvim/recovery/key");
        fs::create_dir_all(&old)?;
        let lock = File::create(old.join("live.lock"))?;
        lock.lock()?;
        fs::write(old.join("live.json"), "in use")?;
        fs::write(old.join("draft.json"), "unsaved")?;
        import(base, true, true)?;
        assert!(!dest.join("live.json").exists());
        assert_eq!(fs::read_to_string(dest.join("draft.json"))?, "unsaved");
        fs::remove_file(dest.join("draft.json"))?;
        drop(lock);
        import(base, true, true)?;
        assert_eq!(fs::read_to_string(dest.join("live.json"))?, "in use");
        assert!(!dest.join("live.lock").exists());
        assert!(!dest.join("draft.json").exists());
        assert!(old.join("draft.json").exists());
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn does_not_copy_symlinks_or_write_through_linked_directories() -> io::Result<()> {
        use std::os::unix::fs::symlink;
        let root = tempfile::tempdir()?;
        let base = root.path();
        let old = base.join("visualvim-poc");
        let dest = base.join(APP_NAME);
        fs::create_dir_all(old.join("sessions"))?;
        fs::create_dir(&dest)?;
        fs::write(old.join("sessions/key.json"), "session")?;
        symlink(old.join("sessions/key.json"), old.join("theme"))?;
        symlink(base, dest.join("sessions"))?;
        assert!(import(base, true, true).is_err());
        assert!(!base.join("key.json").exists());
        assert!(!dest.join("theme").exists());
        Ok(())
    }
}
