use crate::workspace::name;
use ratatui::{
    Frame,
    layout::Rect,
    style::Stylize,
    widgets::{Block, Clear},
};
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

struct Row {
    path: PathBuf,
    label: String,
    dir: bool,
}
pub struct Tree {
    root: PathBuf,
    projects: Vec<PathBuf>,
    solution: Option<String>,
    expanded: HashSet<PathBuf>,
    rows: Vec<Row>,
    dirs: Vec<(PathBuf, Option<std::time::SystemTime>)>,
    files: bool,
    selected: usize,
    offset: usize,
    pub focus: bool,
    pub visible: bool,
    pub area: Rect,
}

fn modified(dir: &Path) -> Option<std::time::SystemTime> {
    dir.metadata().and_then(|m| m.modified()).ok()
}

impl Tree {
    pub fn new(root: PathBuf) -> Self {
        let mut tree = Self {
            root,
            projects: vec![],
            solution: None,
            expanded: HashSet::new(),
            rows: vec![],
            dirs: vec![],
            files: false,
            selected: 0,
            offset: 0,
            focus: false,
            visible: true,
            area: Rect::default(),
        };
        tree.refresh();
        tree
    }
    pub fn catalog(&mut self, solution: Option<String>, projects: Vec<PathBuf>) {
        self.solution = solution;
        self.projects = projects;
        self.selected = 0;
        self.refresh();
    }
    pub fn layout(&self, w: u16, h: u16) -> Rect {
        if !self.visible || h < 4 || w < 72 && !self.focus {
            return Rect::default();
        }
        let width = if w < 72 {
            w.min(32)
        } else {
            (w / 4).clamp(24, 40)
        };
        Rect::new(w - width, 0, width, h)
    }
    fn folder(&mut self, path: PathBuf, depth: usize) {
        self.dirs.push((path.clone(), modified(&path)));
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
        for (file, path) in items {
            let label = name(&path).to_owned();
            self.add(path, label, !file, depth)
        }
    }
    fn add(&mut self, path: PathBuf, label: String, dir: bool, depth: usize) {
        let open = dir && self.expanded.contains(&path);
        let arrow = if open {
            "▾"
        } else if dir {
            "▸"
        } else {
            " "
        };
        self.rows.push(Row {
            path: path.clone(),
            label: format!("{}{arrow} {label}", "  ".repeat(depth)),
            dir,
        });
        if open {
            self.folder(path, depth + 1);
        }
    }
    pub fn refresh(&mut self) {
        let old = self.rows.get(self.selected).map(|r| r.path.clone());
        self.rows.clear();
        self.dirs.clear();
        if self.files || self.solution.is_none() || self.projects.is_empty() {
            self.folder(self.root.clone(), 0);
        } else {
            for p in self.projects.clone() {
                if let Some(parent) = p.parent() {
                    self.add(
                        parent.to_owned(),
                        p.file_stem()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .into_owned(),
                        true,
                        0,
                    );
                }
            }
        }
        self.selected = self
            .rows
            .iter()
            .position(|r| Some(&r.path) == old.as_ref())
            .unwrap_or_else(|| self.selected.min(self.rows.len().saturating_sub(1)));
    }
    pub fn changed(&self) -> bool {
        self.visible && self.dirs.iter().any(|(dir, stamp)| modified(dir) != *stamp)
    }
    pub fn switch(&mut self) {
        self.files = !self.files;
        self.refresh();
    }
    pub fn step(&mut self, delta: isize) {
        self.selected = self
            .selected
            .saturating_add_signed(delta)
            .min(self.rows.len().saturating_sub(1));
    }
    pub fn collapse(&mut self) {
        let Some(row) = self.rows.get(self.selected) else {
            return;
        };
        if self.expanded.remove(&row.path) {
            self.refresh();
        } else if let Some(parent) = row.path.parent()
            && let Some(i) = self.rows.iter().position(|r| r.path == parent)
        {
            self.selected = i;
        }
    }
    pub fn activate(&mut self, y: Option<u16>) -> Option<PathBuf> {
        if let Some(y) = y {
            if y == self.area.y {
                self.switch();
                return None;
            }
            let index = self.offset + usize::from(y - self.area.y - 1);
            self.rows.get(index)?;
            self.selected = index;
        }
        let row = self.rows.get(self.selected)?;
        if !row.dir {
            return Some(row.path.clone());
        }
        if !self.expanded.remove(&row.path) {
            self.expanded.insert(row.path.clone());
        }
        self.refresh();
        None
    }
    pub fn render(&mut self, f: &mut Frame, active: Option<&Path>) {
        let a = self.area.intersection(f.area());
        if a.is_empty() {
            return;
        }
        f.render_widget(Clear, a);
        f.render_widget(
            Block::default().bg(ratatui::style::Color::Rgb(22, 25, 39)),
            a,
        );
        let title = if self.files {
            "Archivos"
        } else {
            self.solution.as_deref().unwrap_or("Explorador")
        };
        f.render_widget(
            format!(" {title}").black().on_cyan(),
            Rect::new(a.x, a.y, a.width, 1),
        );
        if a.width >= 3 {
            f.render_widget(" × ".black().on_cyan(), Rect::new(a.right() - 3, a.y, 3, 1));
        }
        let count = (a.height - 1) as usize;
        self.offset = self
            .offset
            .min(self.selected)
            .max((self.selected + 1).saturating_sub(count))
            .min(self.rows.len().saturating_sub(count));
        for (i, row) in self.rows.iter().enumerate().skip(self.offset).take(count) {
            let style = if i == self.selected && self.focus {
                row.label.as_str().black().on_light_blue()
            } else if Some(row.path.as_path()) == active {
                row.label.as_str().yellow()
            } else if row.dir {
                row.label.as_str().light_blue()
            } else {
                row.label.as_str().white()
            };
            f.render_widget(
                style,
                Rect::new(a.x, a.y + 1 + (i - self.offset) as u16, a.width, 1),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn project_nodes_expand_without_build_artifacts() {
        let temp = tempfile::tempdir().unwrap();
        let src = temp.path().join("src");
        let project = src.join("Api.csproj");
        fs::create_dir_all(src.join("obj")).unwrap();
        fs::write(src.join("Program.cs"), "").unwrap();
        fs::write(&project, "").unwrap();
        let mut tree = Tree::new(temp.path().to_owned());
        tree.catalog(Some("App.sln".into()), vec![project.clone()]);
        assert_eq!(tree.rows.len(), 1);
        tree.activate(None);
        assert_eq!(tree.rows.len(), 3);
        tree.step(1);
        assert_eq!(tree.activate(None), Some(project));
        tree.collapse();
        tree.collapse();
        assert_eq!(tree.rows.len(), 1);
        tree.switch();
        assert_eq!(tree.rows[0].path, src);
    }
    #[test]
    fn narrow_tree_only_appears_when_focused() {
        let temp = tempfile::tempdir().unwrap();
        let mut tree = Tree::new(temp.path().to_owned());
        assert!(tree.layout(52, 20).is_empty());
        tree.focus = true;
        assert!(!tree.layout(52, 20).is_empty());
        tree.visible = false;
        assert!(tree.layout(120, 20).is_empty());
    }
}
