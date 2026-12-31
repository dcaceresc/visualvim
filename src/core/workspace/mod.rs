//! Workspace discovery and path handling.
use crate::i18n::tr;
pub mod files;
pub mod search;
use std::{
    fs, io,
    path::{Path, PathBuf},
};

pub fn name(path: &Path) -> &str {
    path.file_name().and_then(|n| n.to_str()).unwrap_or("?")
}

// MSBuild and solution files can use either separator on both platforms.
pub fn project_path(root: &Path, value: &str) -> PathBuf {
    let path = root.join(value.replace(['/', '\\'], std::path::MAIN_SEPARATOR_STR));
    dunce::canonicalize(&path).unwrap_or(path)
}
pub(super) fn ext(path: &Path) -> String {
    path.extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase()
}

pub fn solution(path: &Path) -> bool {
    matches!(ext(path).as_str(), "sln" | "slnx")
}

pub fn project(path: &Path) -> bool {
    ext(path).ends_with("proj")
}

fn files(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<_> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| (solution(p) || project(p)) && p.is_file())
        .collect();
    files.sort();
    files
}

pub struct Workspace {
    pub root: PathBuf,
    pub file: Option<PathBuf>,
    pub solutions: Vec<PathBuf>,
    pub local: Vec<PathBuf>,
}

impl Workspace {
    pub fn folder(target: &Path) -> io::Result<Self> {
        let root = dunce::canonicalize(target)?;
        if !root.is_dir() {
            return Err(io::Error::other(tr("Elige una carpeta")));
        }
        let (solutions, local) = files(&root).into_iter().partition(|p| solution(p));
        Ok(Self {
            root,
            file: None,
            solutions,
            local,
        })
    }
    pub fn discover(target: &Path) -> io::Result<Self> {
        let path = dunce::canonicalize(target)?;
        let dir = if path.is_dir() {
            path.as_path()
        } else {
            path.parent().unwrap()
        };
        let mut ws = Self {
            root: dir.to_owned(),
            file: None,
            solutions: vec![],
            local: vec![],
        };
        if solution(&path) {
            ws.solutions.push(path);
            return Ok(ws);
        }
        if project(&path) {
            ws.local.push(path);
            return Ok(ws);
        }
        if path.is_file() {
            ws.file = Some(path.clone());
        }
        for ancestor in dir.ancestors() {
            let (solutions, projects): (Vec<_>, _) =
                files(ancestor).into_iter().partition(|p| solution(p));
            if !solutions.is_empty() {
                ws.root = ancestor.to_owned();
                ws.solutions = solutions;
                break;
            }
            if ws.local.is_empty() && !projects.is_empty() {
                ws.root = ancestor.to_owned();
                ws.local = projects;
            }
            if ancestor.join(".git").exists() {
                break;
            }
        }
        Ok(ws)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn solution_root_wins_over_nested_project_but_not_another_repository() {
        let tmp = tempdir().unwrap();
        let base = dunce::canonicalize(tmp.path()).unwrap();
        let dir = base.join("Web API");
        fs::create_dir(&dir).unwrap();
        let file = dir.join("Program.cs");
        let project = dir.join("Web.csproj");
        let a = base.join("A.sln");
        let b = base.join("B.slnx");
        for f in [&file, &project, &a, &b] {
            fs::write(f, "").unwrap();
        }
        let ws = Workspace::discover(&file).unwrap();
        assert_eq!(ws.root, base);
        assert_eq!(ws.file, Some(file.clone()));
        assert_eq!(ws.solutions, [a.clone(), b.clone()]);
        assert_eq!(Workspace::discover(&b).unwrap().solutions, [b]);
        assert_eq!(Workspace::discover(&project).unwrap().local, [project]);
        fs::create_dir(dir.join(".git")).unwrap();
        assert_eq!(Workspace::discover(&file).unwrap().root, dir);
    }
}
