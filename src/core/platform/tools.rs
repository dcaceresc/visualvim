use semver::Version;
use std::{
    env, fs, io,
    path::{Path, PathBuf},
};

fn executable(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::metadata(path).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    }
    #[cfg(windows)]
    path.is_file()
}

fn binary(dir: &Path, name: &str) -> PathBuf {
    dir.join(format!("{name}{}", env::consts::EXE_SUFFIX))
}

// dotnet tool install can generate a .cmd shim instead of a symlink on Windows.
// Resolve its quoted, relative target directly. Never run the script via a shell.
#[cfg(any(windows, test))]
fn roslyn_target(shim: &str) -> Option<PathBuf> {
    let line = shim.lines().find(|line| line.starts_with("\"%~dp0"))?;
    let target = line.strip_prefix("\"%~dp0")?.strip_suffix("\" %*")?;
    let parts: Vec<_> = target.split('\\').collect();
    if !parts.starts_with(&[".store", "roslyn-language-server"])
        || parts.last() != Some(&"roslyn-language-server.exe")
        || parts.iter().any(|part| {
            matches!(*part, "" | "." | "..")
                || !part
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b".-_+".contains(&c))
        })
    {
        return None;
    }
    Some(parts.iter().collect())
}

fn installed(dir: &Path, name: &str) -> Option<PathBuf> {
    let path = binary(dir, name);
    if executable(&path) {
        return Some(path);
    }
    #[cfg(windows)]
    if name == "roslyn-language-server" {
        let shim = fs::read_to_string(dir.join("roslyn-language-server.cmd")).ok()?;
        let target = dir.join(roslyn_target(&shim)?);
        return executable(&target).then_some(target);
    }
    None
}

fn on_path(name: &str) -> Option<PathBuf> {
    env::split_paths(&env::var_os("PATH")?)
        .filter(|dir| dir.is_absolute())
        .find_map(|dir| installed(&dir, name))
}

fn global_tools() -> impl Iterator<Item = PathBuf> {
    env::var_os("DOTNET_CLI_HOME")
        .map(PathBuf::from)
        .into_iter()
        .chain(env::home_dir())
        .filter(|path| path.is_absolute())
        .map(|home| home.join(".dotnet").join("tools"))
}

fn bundled(tools: &Path) -> Option<PathBuf> {
    let os = match env::consts::OS {
        "windows" => "win",
        "linux" => "linux",
        _ => return None,
    };
    let arch = match env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        _ => return None,
    };
    let store = tools.join(".store").join("easydotnet");
    fs::read_dir(store)
        .ok()?
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name();
            let version = Version::parse(name.to_str()?).ok()?;
            let dir = entry
                .path()
                .join("easydotnet")
                .join(name)
                .join("tools")
                .join("netcoredbg")
                .join(format!("{os}-{arch}"));
            let path = binary(&dir, "netcoredbg");
            executable(&path).then_some((version, path))
        })
        .max_by(|a, b| a.0.cmp(&b.0))
        .map(|(_, path)| path)
}

pub fn resolve(name: &str) -> io::Result<PathBuf> {
    if name == "netcoredbg"
        && let Some(value) = env::var_os("VISUALVIM_NETCOREDBG")
    {
        let path = PathBuf::from(value);
        return if executable(&path) {
            dunce::canonicalize(path)
        } else {
            Err(io::Error::new(
                io::ErrorKind::NotFound,
                tr_format!(
                    "Revisa VISUALVIM_NETCOREDBG ({})",
                    "Check VISUALVIM_NETCOREDBG ({})",
                    path.display()
                ),
            ))
        };
    }
    on_path(name)
        .or_else(|| match name {
            "netcoredbg" => global_tools().find_map(|dir| bundled(&dir)),
            "roslyn-language-server" => global_tools().find_map(|dir| installed(&dir, name)),
            _ => None,
        })
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                tr_format!("No se encontró {name}", "Cannot find {name}"),
            )
        })
}

pub fn doctor() -> io::Result<()> {
    for name in [
        "nvim",
        "rg",
        "git",
        "lazygit",
        "gh",
        "dotnet",
        "roslyn-language-server",
        "netcoredbg",
    ] {
        match resolve(name) {
            Ok(path) => println!("{name}  {}", path.display()),
            Err(e) => println!("{name}  {e}"),
        }
    }
    if let Some(dir) = crate::config::state_root() {
        tr_println!("Preferencias  {}", "Preferences  {}", dir.display());
    } else {
        tr_println!(
            "Preferencias  Directorio no disponible",
            "Preferences  Directory unavailable"
        );
    }
    match crate::core::nvim::resources::bundled()? {
        Some(path) => tr_println!("Recursos  {}", "Resources  {}", path.display()),
        None => tr_println!(
            "Recursos  Integrados en el ejecutable",
            "Resources  Embedded in executable"
        ),
    }
    resolve("nvim").map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_only_relative_roslyn_tool_targets() {
        let shim = r#""%~dp0.store\roslyn-language-server\5.13.0-1\tools\net10.0\win-x64\roslyn-language-server.exe" %*"#;
        assert_eq!(
            roslyn_target(&format!("@echo off\r\n{shim}\r\n")),
            Some(PathBuf::from(
                ".store/roslyn-language-server/5.13.0-1/tools/net10.0/win-x64/roslyn-language-server.exe"
            ))
        );
        for invalid in ["..", "D:", "../bin", "%TEMP%", "x & y"] {
            assert!(roslyn_target(&shim.replace("tools", invalid)).is_none());
        }
        assert!(roslyn_target(&shim.replace(".exe", ".cmd")).is_none());
    }

    #[test]
    fn selects_latest_usable_debugger_for_host() {
        let tmp = tempfile::tempdir().unwrap();
        let tools = tmp.path().join("Usuario á").join(".dotnet").join("tools");
        let os = if cfg!(windows) { "win" } else { "linux" };
        let arch = if cfg!(target_arch = "aarch64") {
            "arm64"
        } else {
            "x64"
        };
        let mut expected = None;
        for version in ["3.9.0", "3.10.0", "4.0.0"] {
            let dir = tools
                .join(".store/easydotnet")
                .join(version)
                .join("easydotnet")
                .join(version)
                .join("tools/netcoredbg")
                .join(if version == "4.0.0" {
                    "other".into()
                } else {
                    format!("{os}-{arch}")
                });
            fs::create_dir_all(&dir).unwrap();
            let path = binary(&dir, "netcoredbg");
            fs::write(&path, "").unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
            }
            if version == "3.10.0" {
                expected = Some(path);
            }
        }
        assert_eq!(bundled(&tools), expected);
    }
}
