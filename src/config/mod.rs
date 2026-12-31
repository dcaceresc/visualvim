//! Persistent IDE state. Keep workspace keys compatible with the prototype.
mod migration;
pub mod preferences;
pub mod recovery;
pub use migration::migrate;
use serde_json_lenient::{Value, from_str_lenient};
use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

pub const APP_NAME: &str = "visualvim";

fn base_dir() -> Option<PathBuf> {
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
    Some(base)
}

pub fn state_root() -> Option<PathBuf> {
    Some(base_dir()?.join(APP_NAME))
}

fn key_id(key: &Path) -> String {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut hash = DefaultHasher::new();
    // Keep the original Windows verbatim key so existing selections survive.
    key.canonicalize().as_deref().unwrap_or(key).hash(&mut hash);
    format!("{:016x}", hash.finish())
}

pub fn state_path(key: &Path) -> Option<PathBuf> {
    Some(
        state_root()?
            .join("selections")
            .join(format!("{}.json", key_id(key))),
    )
}

pub fn session_path(root: &Path) -> Option<PathBuf> {
    if env::var_os("VISUALVIM_NO_SESSION").is_some() {
        return None;
    }
    Some(
        state_root()?
            .join("sessions")
            .join(format!("{}.json", key_id(root))),
    )
}

pub fn recovery_dir(root: &Path) -> Option<PathBuf> {
    Some(state_root()?.join("recovery").join(key_id(root)))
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
    let parent = path.parent().unwrap();
    fs::create_dir_all(parent)?;
    let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
    tmp.write_all(data.to_string().as_bytes())?;
    tmp.persist(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json_lenient::json;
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
}
