use super::{Workspace, name};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

pub enum ResultMessage {
    Native(io::Result<Option<PathBuf>>),
    Created(io::Result<Workspace>),
}

pub enum Filter {
    Projects,
    Files,
    Directories,
}

pub fn browse(dir: &Path, filter: Filter) -> io::Result<(PathBuf, Vec<PathBuf>)> {
    let dir = dunce::canonicalize(dir)?;
    let mut entries: Vec<_> = fs::read_dir(&dir)?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_dir()
                || match filter {
                    Filter::Projects => super::solution(p) || super::project(p),
                    Filter::Files => p.is_file(),
                    _ => false,
                }
        })
        .collect();
    entries.sort_by_cached_key(|p| (!p.is_dir(), super::name(p).to_lowercase()));
    if let Some(parent) = dir.parent() {
        entries.insert(0, parent.to_owned());
    }

    Ok((dir, entries))
}

pub fn modified(dir: &Path) -> Option<std::time::SystemTime> {
    dir.metadata().and_then(|m| m.modified()).ok()
}

pub fn children(path: &Path) -> Vec<(bool, PathBuf)> {
    let mut items: Vec<_> = fs::read_dir(path)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let ty = e.file_type().ok()?;
            if !ty.is_file() && !ty.is_dir() {
                return None;
            }
            let path = e.path();
            if ty.is_dir()
                && matches!(
                    name(&path),
                    ".git"
                        | ".vs"
                        | "node_modules"
                        | "obj"
                        | "bin"
                        | "target"
                        | ".angular"
                        | "dist"
                )
            {
                return None;
            }
            Some((!ty.is_dir(), path))
        })
        .collect();
    items.sort();
    items
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_picker_includes_directories_but_explorer_skips_generated_trees() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir(root.join("bin")).unwrap();
        fs::create_dir(root.join("src")).unwrap();
        fs::write(root.join("Demo.SLNX"), "").unwrap();
        fs::write(root.join("notes.txt"), "").unwrap();
        let (dir, paths) = browse(root, Filter::Projects).unwrap();
        assert_eq!(
            paths,
            [
                dir.parent().unwrap().to_owned(),
                dir.join("bin"),
                dir.join("src"),
                dir.join("Demo.SLNX")
            ]
        );
        assert_eq!(
            children(&dir),
            [
                (false, dir.join("src")),
                (true, dir.join("Demo.SLNX")),
                (true, dir.join("notes.txt"))
            ]
        );
    }
}
