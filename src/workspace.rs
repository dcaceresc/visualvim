use roxmltree::Document;
use serde_json_lenient::{Value, from_str_lenient, json};
use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process::Command,
};

pub fn name(path: &Path) -> &str {
    path.file_name().and_then(|n| n.to_str()).unwrap_or("?")
}

// MSBuild and solution files can use either separator on both platforms.
pub fn project_path(root: &Path, value: &str) -> PathBuf {
    let path = root.join(value.replace(['/', '\\'], std::path::MAIN_SEPARATOR_STR));
    dunce::canonicalize(&path).unwrap_or(path)
}
fn ext(path: &Path) -> String {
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
            return Err(io::Error::other("Elige una carpeta"));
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

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum Kind {
    App,
    Library,
    Test,
    Frontend,
    Unknown,
}
impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Self::App => "Aplicación",
            Self::Library => "Biblioteca",
            Self::Test => "Pruebas",
            Self::Frontend => "Frontend",
            Self::Unknown => "Desconocido",
        }
    }
}

fn classify(path: &Path) -> (Kind, Option<String>) {
    if !path.is_file() {
        return (Kind::Unknown, None);
    }
    match ext(path).as_str() {
        "esproj" => return (Kind::Frontend, None),
        "csproj" | "fsproj" | "vbproj" => {}
        _ => return (Kind::Unknown, None),
    }
    let Ok(text) = fs::read_to_string(path) else {
        return (Kind::Unknown, None);
    };
    let Ok(doc) = Document::parse(&text) else {
        return (Kind::Unknown, None);
    };
    let root = doc.root_element();
    let mut targets = root
        .children()
        .filter(|n| n.has_tag_name("PropertyGroup"))
        .flat_map(|n| n.children())
        .filter(|n| n.has_tag_name("TargetFramework") || n.has_tag_name("TargetFrameworks"));
    let framework = targets
        .next()
        .filter(|n| {
            targets.next().is_none() && !n.ancestors().any(|a| a.has_attribute("Condition"))
        })
        .and_then(|n| n.text())
        .map(str::trim)
        .filter(|s| {
            !s.is_empty()
                && s.chars()
                    .all(|c| c.is_ascii_alphanumeric() || ".-; ".contains(c))
        })
        .map(|s| match s.strip_prefix("net") {
            Some(version)
                if version.split_once('.').is_some_and(|(major, minor)| {
                    major.parse::<u16>().is_ok_and(|v| v >= 5) && minor.parse::<u16>().is_ok()
                }) =>
            {
                format!(".NET {version}")
            }
            _ => s.to_owned(),
        });
    (project_kind(root), framework)
}

fn project_kind(root: roxmltree::Node<'_, '_>) -> Kind {
    let sdk = root.attribute("Sdk").unwrap_or_default();
    let mut output = None;
    for n in root.descendants() {
        if (n.has_tag_name("IsTestProject")
            && n.text()
                .is_some_and(|s| s.trim().eq_ignore_ascii_case("true")))
            || (n.has_tag_name("PackageReference")
                && n.attribute("Include") == Some("Microsoft.NET.Test.Sdk"))
        {
            return Kind::Test;
        }
        if n.has_tag_name("OutputType") {
            if n.ancestors().any(|a| a.has_attribute("Condition")) {
                return Kind::Unknown;
            }
            output = n.text().map(|s| s.trim().to_ascii_lowercase());
        }
    }
    match output.as_deref() {
        Some("exe" | "winexe") => Kind::App,
        Some("library") => Kind::Library,
        None if matches!(sdk, "Microsoft.NET.Sdk.Web" | "Microsoft.NET.Sdk.Worker") => Kind::App,
        None if sdk == "Microsoft.NET.Sdk" => Kind::Library,
        _ => Kind::Unknown,
    }
}

pub struct Project {
    pub path: PathBuf,
    pub kind: Kind,
    pub framework: Option<String>,
    inferred: Kind,
    evaluated: [Option<Kind>; 2],
    pub profiles: Vec<String>,
}
impl Project {
    pub fn apply_configuration(&mut self, release: bool) {
        self.kind = self.evaluated[usize::from(release)].unwrap_or(self.inferred);
    }
    pub fn set_evaluation(&mut self, release: bool, kind: Kind) {
        self.evaluated[usize::from(release)] = Some(kind);
        self.apply_configuration(release);
    }
    pub fn title(&self) -> String {
        self.path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    }
}

fn profiles(path: &Path) -> Result<Vec<String>, ()> {
    let file = path
        .parent()
        .ok_or(())?
        .join("Properties/launchSettings.json");
    if !file.exists() {
        return Ok(vec![]);
    }
    let raw = fs::read_to_string(file).map_err(|_| ())?;
    let doc: Value = from_str_lenient(raw.trim_start_matches('\u{feff}')).map_err(|_| ())?;
    let mut names: Vec<_> = doc["profiles"]
        .as_object()
        .ok_or(())?
        .iter()
        .filter(|(k, p)| p["commandName"] == "Project" && !k.chars().any(char::is_control))
        .map(|(k, _)| k.clone())
        .collect();
    names.sort_by_key(|n| n != "https");
    Ok(names)
}

fn dotnet(root: &Path) -> io::Result<Command> {
    let mut cmd = Command::new(crate::tools::resolve("dotnet")?);
    cmd.stdin(std::process::Stdio::null())
        .current_dir(root)
        .env("DOTNET_NOLOGO", "1")
        .env("DOTNET_CLI_TELEMETRY_OPTOUT", "1");
    Ok(cmd)
}

// Local fallback keeps navigation available without a working SDK.
fn fallback(path: &Path) -> Vec<String> {
    let raw = fs::read_to_string(path).unwrap_or_default();
    if ext(path) == "slnx" {
        return Document::parse(&raw)
            .map(|doc| {
                doc.descendants()
                    .filter(|n| n.has_tag_name("Project"))
                    .filter_map(|n| n.attribute("Path").map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default();
    }
    raw.lines()
        .filter(|s| s.trim_start().starts_with("Project("))
        .filter_map(|s| s.split('"').nth(5).map(str::to_owned))
        .collect()
}

pub struct Catalog {
    pub projects: Vec<Project>,
    pub notice: String,
}
impl Catalog {
    pub fn load(root: &Path, sln: Option<&Path>, local: Vec<PathBuf>) -> Self {
        let mut notice = String::new();
        let paths = if let Some(path) = sln {
            let result =
                dotnet(root).and_then(|mut cmd| cmd.arg("sln").arg(path).arg("list").output());
            let lines = match result {
                Ok(out) if out.status.success() => String::from_utf8_lossy(&out.stdout)
                    .lines()
                    .map(|s| s.trim().to_owned())
                    .collect(),
                _ => {
                    notice = "SDK o solución no disponible · lectura local".into();
                    fallback(path)
                }
            };
            lines
                .into_iter()
                .filter(|p| project(Path::new(p)))
                .map(|p| project_path(root, &p))
                .collect()
        } else {
            if !local.is_empty()
                && !dotnet(root)
                    .and_then(|mut cmd| cmd.arg("--version").output())
                    .is_ok_and(|o| o.status.success())
            {
                notice = "SDK .NET no disponible · solo edición".into();
            }
            local
        };
        let projects = paths
            .into_iter()
            .map(|path| {
                let (kind, framework) = classify(&path);
                let profiles = profiles(&path).unwrap_or_else(|_| {
                    notice = "Revisa Properties/launchSettings.json".into();
                    vec![]
                });
                Project {
                    path,
                    kind,
                    framework,
                    inferred: kind,
                    evaluated: [None; 2],
                    profiles,
                }
            })
            .collect();
        Self { projects, notice }
    }
}

// Explicit opt-in only. Evaluation can load repository-provided SDKs and imports.
pub fn evaluate(path: &Path, configuration: &str) -> Option<Kind> {
    let out = dotnet(path.parent()?)
        .ok()?
        .arg("msbuild")
        .arg(path)
        .args(["-nologo", "-getProperty:OutputType,IsTestProject"])
        .arg(format!("-property:Configuration={configuration}"))
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let data: Value = from_str_lenient(std::str::from_utf8(&out.stdout).ok()?).ok()?;
    let props = &data["Properties"];
    if props["IsTestProject"]
        .as_str()
        .is_some_and(|s| s.eq_ignore_ascii_case("true"))
    {
        return Some(Kind::Test);
    }
    match props["OutputType"].as_str()?.to_ascii_lowercase().as_str() {
        "exe" | "winexe" => Some(Kind::App),
        "library" => Some(Kind::Library),
        _ => None,
    }
}

#[derive(Default)]
pub struct Selection {
    pub app: Option<usize>,
    pub profile: usize,
    pub release: bool,
}
impl Selection {
    pub fn config(&self) -> &'static str {
        if self.release { "Release" } else { "Debug" }
    }
    pub fn restore(projects: &[Project], state: &Value) -> Self {
        let mut apps = projects
            .iter()
            .enumerate()
            .filter(|(_, p)| p.kind == Kind::App);
        let saved = state["project"]
            .as_str()
            .map(|p| dunce::canonicalize(p).unwrap_or_else(|_| PathBuf::from(p)));
        let matched = apps.clone().find(|(_, p)| saved.as_ref() == Some(&p.path));
        let app = matched.or_else(|| apps.next()).map(|(i, _)| i);
        let profile = matched
            .and_then(|(_, p)| p.profiles.iter().position(|n| state["profile"] == *n))
            .unwrap_or(0);
        Self {
            app,
            profile,
            release: state["configuration"] == "Release",
        }
    }
    pub fn data(&self, projects: &[Project]) -> Value {
        let app = self.app.map(|i| &projects[i]);
        json!({
            "project":app.map(|p|&p.path),
            "profile":app.and_then(|p|p.profiles.get(self.profile)),
            "configuration":self.config()
        })
    }
}

pub fn state_root() -> Option<PathBuf> {
    #[cfg(windows)]
    let base = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| env::home_dir().map(|p| p.join("AppData").join("Local")))?;
    #[cfg(unix)]
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| env::home_dir().map(|p| p.join(".local/state")))?;
    Some(base.join("visualvim-poc"))
}

pub fn state_dir() -> Option<PathBuf> {
    Some(state_root()?.join("selections"))
}

pub fn state_path(key: &Path) -> Option<PathBuf> {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let base = state_dir()?;
    let mut hash = DefaultHasher::new();
    // Keep the original Windows verbatim key so existing selections survive.
    key.canonicalize().as_deref().unwrap_or(key).hash(&mut hash);
    Some(base.join(format!("{:016x}.json", hash.finish())))
}
pub fn session_path(root: &Path) -> Option<PathBuf> {
    if env::var_os("VISUALVIM_NO_SESSION").is_some() {
        return None;
    }
    Some(
        state_root()?
            .join("sessions")
            .join(state_path(root)?.file_name()?),
    )
}

pub fn read_session(path: Option<&Path>, root: &Path) -> Value {
    let mut data = read_state(path);
    if data["version"] != 1 || data["root"].as_str() != root.to_str() {
        return Value::Null;
    }
    if let Some(tabs) = data["tabs"].as_array_mut() {
        tabs.retain(|tab| {
            tab[0].as_u64().is_some()
                && tab[1].as_str().is_some_and(|name| {
                    let path = Path::new(name);
                    path.is_absolute()
                        && dunce::canonicalize(path)
                            .is_ok_and(|p| p.starts_with(root) && p.is_file())
                })
        });
    }
    data
}

pub fn read_state(path: Option<&Path>) -> Value {
    path.and_then(|p| fs::read_to_string(p).ok())
        .and_then(|s| from_str_lenient(&s).ok())
        .unwrap_or_default()
}
pub fn save(path: &Path, data: &Value) -> io::Result<()> {
    fs::create_dir_all(path.parent().unwrap())?;
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&tmp, data.to_string())?;
    fs::rename(tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn session_skips_missing_files_and_paths_outside_the_workspace() {
        let tmp = tempdir().unwrap();
        let base = dunce::canonicalize(tmp.path()).unwrap();
        let root = base.join("app");
        fs::create_dir(&root).unwrap();
        let doc = root.join("a.txt");
        fs::write(&doc, "hello").unwrap();
        let state = base.join("session.json");
        save(
            &state,
            &json!({"version":1,"root":root,"tabs":[
                [1,doc,true],[2,state,false],[3,root.join("gone.txt"),false],[4,root,false]
            ]}),
        )
        .unwrap();
        assert_eq!(
            read_session(Some(&state), &root)["tabs"],
            json!([[1, doc, true]])
        );
        assert!(read_session(Some(&state), &base).is_null());
    }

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

    #[test]
    fn reports_only_explicit_frameworks() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("Demo.csproj");
        for (body, expected) in [
            (
                "<TargetFramework>net10.0</TargetFramework>",
                Some(".NET 10.0"),
            ),
            ("<TargetFramework>net48</TargetFramework>", Some("net48")),
            (
                "<TargetFrameworks>net8.0;net9.0</TargetFrameworks>",
                Some("net8.0;net9.0"),
            ),
            ("<TargetFramework>$(Target)</TargetFramework>", None),
            (
                "<TargetFramework Condition='test'>net9.0</TargetFramework>",
                None,
            ),
        ] {
            fs::write(
                &path,
                format!("<Project><PropertyGroup>{body}</PropertyGroup></Project>"),
            )
            .unwrap();
            assert_eq!(classify(&path).1.as_deref(), expected);
        }
    }

    #[test]
    fn recognizes_project_types_and_scopes_msbuild_to_configuration() {
        let tmp = tempdir().unwrap();
        for (i, (body, expected)) in [
            ("", Kind::Library),
            ("<OutputType>Exe</OutputType>", Kind::App),
            (
                "<IsTestProject>true</IsTestProject><OutputType>Exe</OutputType>",
                Kind::Test,
            ),
            (
                "<OutputType Condition='false'>Exe</OutputType>",
                Kind::Unknown,
            ),
        ]
        .iter()
        .enumerate()
        {
            let path = tmp.path().join(format!("{i}.csproj"));
            fs::write(&path,format!(r#"<Project Sdk="Microsoft.NET.Sdk"><PropertyGroup>{body}</PropertyGroup></Project>"#)).unwrap();
            assert_eq!(classify(&path).0, *expected);
        }
        let path = tmp.path().join("Ui.esproj");
        fs::write(&path, "<Project/>").unwrap();
        assert_eq!(classify(&path).0, Kind::Frontend);
        let mut project = Project {
            path,
            kind: Kind::Unknown,
            framework: None,
            inferred: Kind::Unknown,
            evaluated: [None; 2],
            profiles: vec![],
        };
        project.set_evaluation(false, Kind::App);
        project.apply_configuration(true);
        assert_eq!(project.kind, Kind::Unknown);
        project.apply_configuration(false);
        assert_eq!(project.kind, Kind::App);
    }

    #[test]
    fn fallback_reads_both_formats_and_preserves_spaces() {
        let tmp = tempdir().unwrap();
        let sln = tmp.path().join("Sample.sln");
        let xml = tmp.path().join("Sample.slnx");
        fs::write(
            &sln,
            r#"Project("{id}") = "Api", "Web Api\Api.csproj", "{id}""#,
        )
        .unwrap();
        fs::write(&xml,r#"<Solution><Folder Name="/src/"><Project Path="Web Api/Api.csproj"/></Folder></Solution>"#).unwrap();
        assert_eq!(fallback(&sln), [r"Web Api\Api.csproj"]);
        assert_eq!(fallback(&xml), ["Web Api/Api.csproj"]);
        assert_ne!(state_path(&sln), state_path(&xml));
    }

    #[test]
    fn solution_paths_and_previous_selections_survive_separator_changes() {
        let tmp = tempdir().unwrap();
        let root = dunce::canonicalize(tmp.path()).unwrap();
        let dir = root.join("Mi aplicación");
        fs::create_dir(&dir).unwrap();
        let file = dir.join("Prueba.csproj");
        fs::write(&file, "<Project/>").unwrap();
        let project = project_path(&root, r"Mi aplicación\Prueba.csproj");
        assert_eq!(project, file);
        assert_eq!(project_path(&root, "Mi aplicación/Prueba.csproj"), file);
        assert_eq!(project_path(&root, file.to_str().unwrap()), file);
        assert_eq!(state_path(&file), state_path(&file.canonicalize().unwrap()));
        let projects = [Project {
            path: project,
            kind: Kind::App,
            framework: None,
            inferred: Kind::App,
            evaluated: [None; 2],
            profiles: vec!["https".into(), "http".into()],
        }];
        let prefs = tmp.path().join("state/prefs.json");
        save(&prefs, &json!({})).unwrap();
        save(&prefs, &json!({"project":file.canonicalize().unwrap(),"profile":"http","configuration":"Release"})).unwrap();
        let restored = Selection::restore(&projects, &read_state(Some(&prefs)));
        assert_eq!(restored.profile, 1);
        assert!(restored.release);
    }

    #[test]
    fn persists_only_selection_and_discards_stale_profiles() {
        let tmp = tempdir().unwrap();
        let path = tmp.path().join("Api.csproj");
        let props = tmp.path().join("Properties");
        fs::create_dir(&props).unwrap();
        fs::write(
            props.join("launchSettings.json"),
            r#"{"profiles":{
            "http":{"commandName":"Project","environmentVariables":{"key":"private"}},
            "IIS":{"commandName":"IISExpress"},
            "https":{"commandName":"Project"}
        }}"#,
        )
        .unwrap();
        let names = profiles(&path).unwrap();
        assert_eq!(names, ["https", "http"]);
        let mut projects = vec![Project {
            path,
            profiles: names,
            kind: Kind::App,
            framework: None,
            inferred: Kind::App,
            evaluated: [None; 2],
        }];
        let selected = Selection {
            app: Some(0),
            profile: 1,
            release: true,
        };
        let state = tmp.path().join("state/prefs.json");
        save(&state, &selected.data(&projects)).unwrap();
        let stored = read_state(Some(&state));
        assert!(!stored.to_string().contains("private"));
        assert_eq!(Selection::restore(&projects, &stored).profile, 1);
        projects[0].profiles.pop();
        assert_eq!(Selection::restore(&projects, &stored).profile, 0);
        projects[0].kind = Kind::Library;
        assert_eq!(Selection::restore(&projects, &stored).app, None);
    }
}
