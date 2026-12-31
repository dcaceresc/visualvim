use crate::i18n::tr;
use roxmltree::Document;
use std::{fs, path::Path};
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum View {
    Dependencies,
    NuGet,
}

pub struct Entry {
    pub label: String,
    pub line: u64,
}

// Read only declarations in the project file. Never evaluate MSBuild imports.
pub fn entries(path: &Path, view: View) -> Result<Vec<Entry>, &'static str> {
    let text = fs::read_to_string(path).map_err(|_| tr("Proyecto ilegible"))?;
    let doc = Document::parse(&text).map_err(|_| tr("XML no válido"))?;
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
