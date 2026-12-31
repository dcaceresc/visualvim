mod references;
use crate::{ui, workspace::name};
use ratatui::{
    Frame,
    layout::Rect,
    text::Span,
    widgets::{Block, Clear},
};
use references::References;
pub use references::View;
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};
use unicode_width::UnicodeWidthStr;

pub const DOCK_WIDTH: u16 = 100;
pub const MIN_EDITOR: u16 = 76;

struct Row {
    path: PathBuf,
    label: String,
    dir: bool,
    depth: usize,
    project: Option<usize>,
    icon: &'static str,
}
pub struct Tree {
    root: PathBuf,
    projects: Vec<PathBuf>,
    solution: Option<String>,
    expanded: HashSet<PathBuf>,
    rows: Vec<Row>,
    references: Option<References>,
    dirs: Vec<(PathBuf, Option<std::time::SystemTime>)>,
    files: bool,
    active: Option<PathBuf>,
    selected: usize,
    visited: bool,
    offset: usize,
    pub focus: bool,
    pub visible: bool,
    pub area: Rect,
}

fn modified(dir: &Path) -> Option<std::time::SystemTime> {
    dir.metadata().and_then(|m| m.modified()).ok()
}

fn file_icon(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "cs" => "C#",
        "fs" | "fsx" => "F#",
        "vb" => "VB",
        "csproj" | "fsproj" | "vbproj" | "esproj" => "◇",
        "sln" | "slnx" => "◈",
        "json" | "jsonc" => "{}",
        "xml" | "props" | "targets" | "html" | "cshtml" | "razor" => "<>",
        "md" => "MD",
        "js" | "jsx" => "JS",
        "ts" | "tsx" => "TS",
        "rs" => "RS",
        "yml" | "yaml" => "Y",
        "css" => "#",
        "png" | "jpeg" | "jpg" | "svg" => "▧",
        _ => "▤",
    }
}

impl Tree {
    pub fn new(root: PathBuf) -> Self {
        let mut tree = Self {
            root,
            projects: vec![],
            solution: None,
            expanded: HashSet::new(),
            rows: vec![],
            references: None,
            dirs: vec![],
            files: false,
            active: None,
            selected: 0,
            visited: false,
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
        self.reveal_active();
    }
    fn solution_view(&self) -> bool {
        !self.files && self.solution.is_some() && !self.projects.is_empty()
    }
    fn header_height(&self) -> u16 {
        if self.solution_view() { 2 } else { 1 }
    }
    pub fn reveal(&mut self, active: Option<&Path>) {
        if self.active.as_deref() == active {
            return;
        }
        self.active = active.map(Path::to_path_buf);
        if !self.focus && self.visible {
            self.reveal_active();
        }
    }
    pub fn reveal_active(&mut self) {
        self.references = None;
        self.visited = false;
        if let Some(path) = &self.active {
            let root = if self.solution_view() {
                self.projects
                    .iter()
                    .filter_map(|p| p.parent())
                    .filter(|p| path.starts_with(p))
                    .max_by_key(|p| p.components().count())
            } else {
                Some(self.root.as_path())
            };
            if let Some(root) = root {
                for dir in path
                    .ancestors()
                    .skip(1)
                    .take_while(|dir| dir.starts_with(root))
                {
                    self.expanded.insert(dir.to_owned());
                }
            }
        }
        self.refresh();
        if let Some(i) = self
            .rows
            .iter()
            .position(|r| Some(&r.path) == self.active.as_ref())
        {
            self.selected = i;
        }
    }
    pub fn layout(&self, w: u16, h: u16, dock: u16) -> Rect {
        if !self.visible || h < 4 || w < DOCK_WIDTH && !self.focus {
            return Rect::default();
        }
        let width = if w < DOCK_WIDTH { w.min(32) } else { dock };
        let x = if w < DOCK_WIDTH { w - width } else { 0 };
        Rect::new(x, 0, width, h)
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
        let icon = if depth == 0 && self.solution_view() {
            if open { "▾ ◇" } else { "▸ ◇" }
        } else if dir {
            if open { "▾ ▱" } else { "▸ ▰" }
        } else {
            file_icon(&path)
        };
        self.rows.push(Row {
            path: path.clone(),
            depth,
            project: None,
            icon,
            label: label.chars().filter(|c| !c.is_control()).collect(),
            dir,
        });
        if open {
            self.folder(path, depth + 1);
        }
    }
    pub fn refresh(&mut self) {
        if let Some(refs) = &mut self.references
            && refs.changed()
        {
            refs.reload();
        }
        let old = self
            .rows
            .get(self.selected)
            .map(|r| (r.path.clone(), r.project));
        self.rows.clear();
        self.dirs.clear();
        if !self.solution_view() {
            self.folder(self.root.clone(), 0);
        } else {
            for (index, p) in self.projects.clone().into_iter().enumerate() {
                if let Some(parent) = p.parent() {
                    let start = self.rows.len();
                    self.add(
                        parent.to_owned(),
                        p.file_stem()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .into_owned(),
                        true,
                        0,
                    );
                    for row in &mut self.rows[start..] {
                        row.project = Some(index);
                    }
                }
            }
        }
        self.selected = self
            .rows
            .iter()
            .position(|r| {
                old.as_ref()
                    .is_some_and(|(path, project)| path == &r.path && *project == r.project)
            })
            .unwrap_or_else(|| self.selected.min(self.rows.len().saturating_sub(1)));
    }
    pub fn changed(&self) -> bool {
        self.visible
            && (self.references.as_ref().is_some_and(References::changed)
                || self.dirs.iter().any(|(dir, stamp)| modified(dir) != *stamp))
    }
    pub fn switch(&mut self) {
        if self.solution.is_some() && !self.projects.is_empty() {
            self.files = !self.files;
            self.reveal_active();
        }
    }
    pub fn step(&mut self, delta: isize) {
        if let Some(refs) = &mut self.references {
            return refs.step(delta);
        }
        self.selected = self
            .selected
            .saturating_add_signed(delta)
            .min(self.rows.len().saturating_sub(1));
    }
    pub fn collapse(&mut self) {
        if self.back() {
            return;
        }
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
    pub fn activate(&mut self, click: Option<(u16, u16)>) -> Option<(PathBuf, u64)> {
        if let Some((x, y)) = click {
            if y == self.area.y {
                if !self.back() {
                    self.switch();
                }
                return None;
            }
            if let Some(buttons) = self.footer(self.area)
                && y >= self.area.bottom() - 2
            {
                if let Some((_, view, _)) = buttons
                    .into_iter()
                    .find(|(rect, _, _)| rect.contains((x, y).into()))
                {
                    self.show(view);
                }
                return None;
            }
        }
        let y = click.map(|(_, y)| y);
        if let Some(refs) = &mut self.references {
            let target = refs.activate(self.area, y);
            if target.is_some() {
                self.back();
            }
            return target;
        }
        if let Some(y) = y {
            let index =
                self.offset + usize::from(y.checked_sub(self.area.y + self.header_height())?);
            self.rows.get(index)?;
            self.selected = index;
        }
        let row = self.rows.get(self.selected)?;
        if !row.dir {
            return Some((row.path.clone(), 0));
        }
        if !self.expanded.remove(&row.path) {
            self.expanded.insert(row.path.clone());
        }
        self.refresh();
        None
    }
    pub fn render(&mut self, f: &mut Frame, focused: bool, active: Option<&Path>) {
        let a = self.area.intersection(f.area());
        if a.is_empty() {
            return;
        }
        f.render_widget(Clear, a);
        f.render_widget(Block::default().style(ui::theme().panel), a);
        if a.width >= 3 {
            f.render_widget(" × ", Rect::new(a.right() - 3, a.y, 3, 1));
        }
        self.render_footer(f, a);
        let mut a = a;
        if self.footer(a).is_some() {
            a.height -= 2;
        }
        if let Some(refs) = &mut self.references {
            refs.render(f, a, focused);
            return;
        }
        let title = if self.solution_view() {
            "Solución · Tab"
        } else if self.solution.is_some() && !self.projects.is_empty() {
            "Archivos · Tab"
        } else {
            "Explorador"
        };
        ui::header(
            f,
            Rect::new(a.x, a.y, a.width.saturating_sub(3), 1),
            '▤',
            title,
            focused,
        );
        let header = self.header_height();
        if header == 2 && a.height > 1 {
            let name = self.solution.as_deref().unwrap_or_default();
            let title = ui::middle(
                &format!("  ◈ {name} ({})", self.projects.len()),
                a.width as usize,
            );
            f.render_widget(
                Span::styled(title, ui::theme().bar),
                Rect::new(a.x, a.y + 1, a.width, 1),
            );
        }
        let count = a.height.saturating_sub(header) as usize;
        self.offset = self
            .offset
            .min(self.selected)
            .max((self.selected + 1).saturating_sub(count))
            .min(self.rows.len().saturating_sub(count));
        self.visited |= focused && !self.rows.is_empty();
        for (i, row) in self.rows.iter().enumerate().skip(self.offset).take(count) {
            let current = Some(row.path.as_path()) == active;
            let selected = i == self.selected && (focused || self.visited && !current);
            let style = if current {
                ui::theme().current
            } else if row.dir {
                ui::theme().accent
            } else {
                ui::theme().panel
            };
            let y = a.y + header + (i - self.offset) as u16;
            let indent = (row.depth * 2).min(a.width.saturating_sub(14) as usize / 2 * 2);
            // Reserve the disclosure arrow column for files too, keeping sibling names aligned.
            let pad = 3usize.saturating_sub(row.icon.width());
            let prefix = format!(
                "{}{}{} ",
                "│ ".repeat(indent / 2),
                " ".repeat(pad),
                row.icon
            );
            let width = a.width.saturating_sub(2 + prefix.width() as u16);
            let text = format!("{prefix}{}", ui::middle(&row.label, width as usize));
            ui::list_row(
                f,
                Rect::new(a.x, y, a.width, 1),
                &text,
                style,
                selected,
                focused,
            );
            if !selected && !current && width > 0 {
                let theme = ui::theme();
                let icon_style = match row.icon {
                    "C#" | "F#" | "VB" => theme.run,
                    "{}" | "<>" | "JS" => theme.warning,
                    _ => theme.accent,
                };
                let x = a.x + 2 + indent as u16 + pad as u16;
                let (x, symbol) = if let Some((arrow, symbol)) = row.icon.split_once(' ') {
                    f.render_widget(Span::styled(arrow, theme.secondary), Rect::new(x, y, 1, 1));
                    (x + 2, symbol)
                } else {
                    (x, row.icon)
                };
                f.render_widget(
                    Span::styled(symbol, icon_style),
                    Rect::new(x, y, symbol.width() as u16, 1),
                );
            }
            if (focused && selected) || (!focused && current) {
                ui::gradient(f, Rect::new(a.x, y, a.width, 1), false);
            }
            if current && a.width > 1 {
                f.render_widget(Span::raw("•"), Rect::new(a.x + 1, y, 1, 1));
            }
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
        assert_eq!(tree.activate(None), Some((project, 0)));
        tree.collapse();
        tree.collapse();
        assert_eq!(tree.rows.len(), 1);
        tree.switch();
        assert_eq!(tree.rows[0].path, src);
    }
    #[test]
    fn footer_follows_selected_project_and_keeps_tree_position() {
        let tmp = tempfile::tempdir().unwrap();
        let mut projects = vec![];
        for id in ["First", "Second"] {
            let dir = tmp.path().join(id);
            fs::create_dir(&dir).unwrap();
            let path = dir.join(format!("{id}.csproj"));
            fs::write(
                &path,
                r#"<Project><ItemGroup>
                <ProjectReference Include="../Ref.csproj"/>
                <PackageReference Include="Pkg" Version="1.0"/>
                </ItemGroup></Project>"#,
            )
            .unwrap();
            projects.push(path);
        }
        let mut tree = Tree::new(tmp.path().to_owned());
        tree.catalog(Some("Demo.sln".into()), projects.clone());
        tree.area = Rect::new(3, 2, 22, 8);
        tree.step(1);
        tree.activate(None);
        tree.step(1);
        let selected = tree.selected;
        tree.activate(Some((19, 9)));
        assert!(tree.references.is_some());
        assert_eq!(tree.activate(Some((4, 8))), None);
        assert_eq!(tree.activate(None), Some((projects[1].clone(), 3)));
        assert_eq!(tree.selected, selected);
        tree.activate(Some((3, 9)));
        assert_eq!(tree.activate(Some((4, 4))), Some((projects[1].clone(), 2)));
        assert!(!tree.back());
    }

    #[test]
    fn icons_distinguish_file_types_without_a_special_font() {
        for (file, icon) in [
            ("Web.CS", "C#"),
            ("app.json", "{}"),
            ("Api.csproj", "◇"),
            ("Index.razor", "<>"),
            ("README.md", "MD"),
        ] {
            assert_eq!(file_icon(Path::new(file)), icon);
        }
    }

    #[test]
    fn sibling_labels_align_across_folders_and_file_types() {
        let temp = tempfile::tempdir().unwrap();
        fs::create_dir(temp.path().join("src")).unwrap();
        for file in ["App.cs", "Data.json", "Notes.txt"] {
            fs::write(temp.path().join(file), "").unwrap();
        }
        let mut tree = Tree::new(temp.path().to_owned());
        tree.area = Rect::new(0, 0, 28, 5);
        let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(28, 5)).unwrap();
        term.draw(|f| tree.render(f, false, None)).unwrap();
        let buf = term.backend().buffer();
        for (y, label) in [(1, "s"), (2, "A"), (3, "D"), (4, "N")] {
            assert_eq!(buf[(6, y)].symbol(), label);
        }
        assert_ne!(buf[(2, 1)].fg, buf[(4, 1)].fg);
        assert_eq!(buf[(0, 0)].symbol(), "▤");
    }
    fn tree_area(tree: &Tree, width: u16) -> Rect {
        let sizes = crate::ui::layout::Panels::default().sizes((width, 20), true);
        tree.layout(width, 20, sizes.tree)
    }

    #[test]
    fn docking_preserves_minimum_editor_width() {
        let temp = tempfile::tempdir().unwrap();
        let mut tree = Tree::new(temp.path().to_owned());
        for w in [52, 71, 72, 80, 99] {
            assert!(tree_area(&tree, w).is_empty());
        }
        for w in 100..=200 {
            let area = tree_area(&tree, w);
            assert_eq!(area.x, 0);
            assert!(area.width >= 24 && w - area.width >= MIN_EDITOR);
        }
        tree.visible = false;
        assert!(tree_area(&tree, 145).is_empty());
    }
    #[test]
    fn reveal_active_document_without_taking_focus() {
        let temp = tempfile::tempdir().unwrap();
        let project = temp.path().join("Api");
        let file = project.join("Endpoints").join("Items.cs");
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, "").unwrap();
        let mut tree = Tree::new(temp.path().to_owned());
        tree.catalog(Some("Demo.slnx".into()), vec![project.join("Api.csproj")]);
        tree.reveal(Some(&file));
        assert!(!tree.focus);
        assert_eq!(tree.rows[tree.selected].path, file);
        tree.area = tree_area(&tree, 120);
        assert_eq!(tree.activate(Some((3, 4))), Some((file.clone(), 0)));
        tree.switch();
        assert_eq!(tree.rows[tree.selected].path, file);
    }
    #[test]
    fn tree_cursor_survives_focus_changes_without_moving_the_open_file() {
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join("a.cs");
        fs::write(&file, "").unwrap();
        fs::write(temp.path().join("b.cs"), "").unwrap();
        let mut tree = Tree::new(temp.path().to_owned());
        tree.area = Rect::new(0, 0, 24, 4);
        tree.reveal(Some(&file));
        tree.step(1);
        let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(24, 4)).unwrap();
        for (focus, mark) in [(false, " "), (true, ">"), (false, "·"), (true, ">")] {
            term.draw(|f| tree.render(f, focus, Some(&file))).unwrap();
            let buf = term.backend().buffer();
            assert_eq!(buf[(1, 1)].symbol(), "•");
            assert_eq!(buf[(0, 2)].symbol(), mark);
            let y = if focus { 2 } else { 1 };
            assert_eq!(buf[(0, y)].bg, ratatui::style::Color::Rgb(19, 112, 134));
            assert_eq!(buf[(23, y)].bg, ratatui::style::Color::Rgb(115, 65, 179));
            assert_eq!(buf[(0, 3 - y)].bg, buf[(23, 3 - y)].bg);
        }
    }
    #[test]
    fn narrow_tree_only_appears_when_focused() {
        let temp = tempfile::tempdir().unwrap();
        let mut tree = Tree::new(temp.path().to_owned());
        assert!(tree_area(&tree, 52).is_empty());
        tree.focus = true;
        assert!(!tree_area(&tree, 52).is_empty());
        tree.visible = false;
        assert!(tree_area(&tree, 120).is_empty());
    }
}
