//! A portable bundle ships its runtime beside the executable. Cargo installs
//! only the binary, so keep an identical copy for standalone launches.
use crate::i18n::tr;
use std::{
    env, fs, io,
    path::{Path, PathBuf},
};
use tempfile::TempDir;

macro_rules! runtime {
    ($($file:literal),+ $(,)?) => {
        &[$(($file, include_bytes!(concat!("../../../assets/nvim/", $file)) as &[u8])),+]
    };
}

const FILES: &[(&str, &[u8])] = runtime!(
    "init.lua",
    "navigation.lua",
    "groups.lua",
    "recovery.lua",
    "codemap.lua",
    "symbols.lua",
    "completion.lua",
    "after/syntax/cs.vim",
);

pub fn bundled() -> io::Result<Option<PathBuf>> {
    let exe = dunce::canonicalize(env::current_exe()?)?;
    let dir = exe
        .parent()
        .ok_or_else(|| io::Error::other(tr("Ejecutable sin directorio")))?;
    locate(dir)
}

fn locate(dir: &Path) -> io::Result<Option<PathBuf>> {
    let root = dir.join("assets/nvim");
    if !root.try_exists()? {
        return Ok(None);
    }
    // Never mix versions, or load an unrelated Lua runtime from the working directory.
    for &(name, expected) in FILES {
        let file = root.join(name);
        if !fs::read(&file).is_ok_and(|data| data == expected) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                tr_format!(
                    "Recurso ausente o incompatible: {}. Vuelve a extraer el paquete completo.",
                    "Missing or incompatible resource: {}. Extract the entire package again.",
                    file.display()
                ),
            ));
        }
    }
    Ok(Some(root))
}

pub enum Runtime {
    Bundled(PathBuf),
    Embedded(TempDir),
}

impl Runtime {
    pub fn prepare() -> io::Result<Self> {
        if let Some(dir) = bundled()? {
            return Ok(Self::Bundled(dir));
        }
        let dir = tempfile::Builder::new()
            .prefix("visualvim-nvim-")
            .tempdir()?;
        extract(dir.path())?;
        Ok(Self::Embedded(dir))
    }

    pub fn init(&self) -> PathBuf {
        let root = match self {
            Self::Bundled(path) => path.as_path(),
            Self::Embedded(dir) => dir.path(),
        };
        root.join("init.lua")
    }
}

fn extract(dir: &Path) -> io::Result<()> {
    for &(name, data) in FILES {
        let file = dir.join(name);
        fs::create_dir_all(file.parent().unwrap())?;
        fs::write(file, data)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portable_runtime_is_complete_and_matches_the_binary() {
        let tmp = tempfile::tempdir().unwrap();
        let bin = tmp.path().join("Aplicación de prueba");
        let root = bin.join("assets/nvim");
        assert!(locate(&bin).unwrap().is_none());
        extract(&root).unwrap();
        assert_eq!(locate(&bin).unwrap().as_ref(), Some(&root));
        let syntax = root.join("after/syntax/cs.vim");
        fs::write(&syntax, "old version").unwrap();
        assert_eq!(locate(&bin).unwrap_err().kind(), io::ErrorKind::InvalidData);
        fs::remove_file(syntax).unwrap();
        assert!(locate(&bin).unwrap_err().to_string().contains("cs.vim"));
    }
}
