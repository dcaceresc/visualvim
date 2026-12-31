use super::{Tree, modified, name, ui};
use ratatui::{Frame, layout::Rect, text::Span, widgets::Paragraph};
use roxmltree::Document;
use std::{
    fs,
    path::{Path, PathBuf},
    time::SystemTime,
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum View {
    Dependencies,
    NuGet,
}

impl View {
    fn title(self) -> &'static str {
        match self {
            Self::Dependencies => "Dependencias",
            Self::NuGet => "NuGet",
        }
    }
}

struct Entry {
    label: String,
    line: u64,
}

// Read only declarations in the project file. Never evaluate MSBuild imports.
fn entries(path: &Path, view: View) -> Result<Vec<Entry>, &'static str> {
    let text = fs::read_to_string(path).map_err(|_| "Proyecto ilegible")?;
    let doc = Document::parse(&text).map_err(|_| "XML no válido")?;
    let mut rows = Vec::new();
    for node in doc.descendants().filter(|n| n.is_element()) {
        let kind = node.tag_name().name();
        let Some(id) = node
            .attribute("Include")
            .or_else(|| node.attribute("Update"))
        else {
            continue;
        };
        let label = match (view, kind) {
            (View::NuGet, "PackageReference") => {
                let version = ["VersionOverride", "Version"].into_iter().find_map(|key| {
                    node.attribute(key)
                        .or_else(|| node.children().find(|c| c.has_tag_name(key))?.text())
                });
                match version {
                    Some(v) => format!("{id}  {}", v.trim()),
                    None => id.to_owned(),
                }
            }
            (View::Dependencies, "ProjectReference") => {
                format!("◇ {}", id.rsplit(['/', '\\']).next().unwrap_or(id))
            }
            (View::Dependencies, "FrameworkReference") => format!("FX {id}"),
            (View::Dependencies, "Reference") => format!("◈ {id}"),
            (View::Dependencies, "Analyzer") => format!("A  {id}"),
            _ => continue,
        };
        rows.push(Entry {
            label: label.chars().filter(|c| !c.is_control()).collect(),
            line: doc.text_pos_at(node.range().start).row.into(),
        });
    }
    Ok(rows)
}

pub(super) struct References {
    project: PathBuf,
    view: View,
    stamp: Option<SystemTime>,
    rows: Vec<Entry>,
    empty: &'static str,
    selected: usize,
    offset: usize,
}

impl References {
    fn load(project: PathBuf, view: View) -> Self {
        let stamp = modified(&project);
        let (rows, empty) = match entries(&project, view) {
            Ok(rows) => (rows, "Sin declaraciones"),
            Err(msg) => (vec![], msg),
        };
        Self {
            project,
            view,
            stamp,
            rows,
            empty,
            selected: 0,
            offset: 0,
        }
    }

    pub(super) fn changed(&self) -> bool {
        modified(&self.project) != self.stamp
    }

    pub(super) fn reload(&mut self) {
        let selected = self.selected;
        *self = Self::load(self.project.clone(), self.view);
        self.step(selected as isize);
    }

    pub(super) fn step(&mut self, delta: isize) {
        self.selected = self
            .selected
            .saturating_add_signed(delta)
            .min(self.rows.len().saturating_sub(1));
    }

    pub(super) fn activate(&mut self, area: Rect, y: Option<u16>) -> Option<(PathBuf, u64)> {
        if let Some(y) = y {
            let index = self.offset + usize::from(y.checked_sub(area.y + 2)?);
            self.rows.get(index)?;
            self.selected = index;
        }
        let row = self.rows.get(self.selected)?;
        Some((self.project.clone(), row.line))
    }

    pub(super) fn render(&mut self, f: &mut Frame, area: Rect, focused: bool) {
        ui::header(
            f,
            Rect::new(area.x, area.y, area.width.saturating_sub(3), 1),
            '◇',
            &format!("‹ {}", self.view.title()),
            focused,
        );
        if area.height < 2 {
            return;
        }
        let title = format!("{} ({})", name(&self.project), self.rows.len());
        f.render_widget(
            Span::styled(ui::middle(&title, area.width as usize), ui::theme().section),
            Rect::new(area.x, area.y + 1, area.width, 1),
        );
        let count = area.height.saturating_sub(2) as usize;
        if count == 0 {
            return;
        }
        if self.rows.is_empty() {
            f.render_widget(
                Span::styled(self.empty, ui::theme().secondary),
                Rect::new(area.x, area.y + 2, area.width, 1),
            );
            return;
        }
        self.offset = self
            .offset
            .min(self.selected)
            .max((self.selected + 1).saturating_sub(count))
            .min(self.rows.len().saturating_sub(count));
        for (i, entry) in self.rows.iter().enumerate().skip(self.offset).take(count) {
            let rect = Rect::new(area.x, area.y + 2 + (i - self.offset) as u16, area.width, 1);
            ui::list_row(
                f,
                rect,
                &ui::middle(&entry.label, area.width.saturating_sub(2) as usize),
                ui::theme().panel,
                i == self.selected,
                focused,
            );
            if focused && i == self.selected {
                ui::gradient(f, rect, false);
            }
        }
    }
}

impl Tree {
    fn project(&self) -> Option<&Path> {
        if let Some(refs) = &self.references {
            return Some(&refs.project);
        }
        if self.solution_view() {
            let index = self.rows.get(self.selected)?.project?;
            return self.projects.get(index).map(PathBuf::as_path);
        }
        let selected = self
            .rows
            .get(self.selected)
            .map(|r| r.path.as_path())
            .or(self.active.as_deref());
        if let Some(path) = selected {
            if let Some(project) = self.projects.iter().find(|p| p.as_path() == path) {
                return Some(project);
            }
            if let Some(project) = self
                .projects
                .iter()
                .filter(|p| p.parent().is_some_and(|root| path.starts_with(root)))
                .max_by_key(|p| p.components().count())
            {
                return Some(project);
            }
        }
        if self.projects.len() == 1 {
            Some(&self.projects[0])
        } else {
            None
        }
    }

    pub fn show(&mut self, view: View) {
        if self.references.as_ref().is_some_and(|r| r.view == view) {
            self.references = None;
        } else if let Some(project) = self.project() {
            self.references = Some(References::load(project.to_owned(), view));
        }
    }

    pub fn back(&mut self) -> bool {
        self.references.take().is_some()
    }

    pub(super) fn footer(&self, area: Rect) -> Option<[(Rect, View, &'static str); 2]> {
        if self.projects.is_empty() || area.height < 6 || area.width < 12 {
            return None;
        }
        let (label, w) = if area.width >= 22 {
            ("[Dependencias]", 14)
        } else {
            ("[D]", 3)
        };
        let y = area.bottom() - 1;
        Some([
            (Rect::new(area.x, y, w, 1), View::Dependencies, label),
            (Rect::new(area.x + w + 1, y, 7, 1), View::NuGet, "[NuGet]"),
        ])
    }

    pub(super) fn render_footer(&self, f: &mut Frame, area: Rect) {
        let Some(buttons) = self.footer(area) else {
            return;
        };
        let theme = ui::theme();
        let available = self.project().is_some();
        f.render_widget(
            Paragraph::new("─".repeat(area.width as usize)).style(theme.secondary),
            Rect::new(area.x, area.bottom() - 2, area.width, 1),
        );
        for (rect, view, label) in buttons {
            let style = if self.references.as_ref().is_some_and(|r| r.view == view) {
                theme.focused_tab
            } else if available {
                theme.accent
            } else {
                theme.secondary
            };
            f.render_widget(Span::styled(label, style), rect);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declared_references_keep_versions_and_source_lines() {
        let folder = tempfile::tempdir().unwrap();
        let project = folder.path().join("Example.csproj");
        fs::write(
            &project,
            r#"<Project xmlns="http://schemas.microsoft.com/developer/msbuild/2003">
<ItemGroup>
<ProjectReference Include="..\Library\Library.csproj" />
<FrameworkReference Include="Microsoft.AspNetCore.App" />
<PackageReference Include="Core"><Version>1.2.3</Version></PackageReference>
<PackageReference Update="More" VersionOverride="4.0" Version="3.0" />
<PackageReference Include="Central" />
<PackageReference Remove="Old" />
</ItemGroup></Project>"#,
        )
        .unwrap();
        let deps = entries(&project, View::Dependencies).unwrap();
        assert_eq!(deps.len(), 2);
        assert_eq!(deps[0].label, "◇ Library.csproj");
        let pkgs = entries(&project, View::NuGet).unwrap();
        assert_eq!(pkgs.len(), 3);
        assert_eq!(pkgs[0].line, 5);
        assert_eq!(pkgs[0].label, "Core  1.2.3");
        assert_eq!(pkgs[1].label, "More  4.0");
        assert_eq!(pkgs[2].label, "Central");
    }

    #[test]
    fn invalid_or_missing_project_does_not_open_a_stale_entry() {
        let folder = tempfile::tempdir().unwrap();
        let project = folder.path().join("Example.csproj");
        fs::write(
            &project,
            "<Project><PackageReference Include='Core'/></Project>",
        )
        .unwrap();
        let mut refs = References::load(project.clone(), View::NuGet);
        assert_eq!(refs.rows.len(), 1);
        fs::write(&project, "<Project>").unwrap();
        refs.reload();
        assert_eq!(refs.empty, "XML no válido");
        assert!(refs.activate(Rect::default(), None).is_none());
        fs::remove_file(project).unwrap();
        assert!(refs.changed());
        refs.reload();
        assert_eq!(refs.empty, "Proyecto ilegible");
    }
}
