//! Both executables read the same installation metadata. The ZIP has no marker.
use std::{
    env, fs, io,
    path::{Path, PathBuf},
    sync::OnceLock,
};

fn installed_root(exe: &Path) -> io::Result<Option<PathBuf>> {
    let data = match fs::read_to_string(exe.with_file_name("GL1F0.installed")) {
        Ok(value) => value,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    let path = PathBuf::from(data.trim_start_matches('\u{feff}').trim_end());
    if !path.is_absolute() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Pasta de dados inválida em GL1F0.installed",
        ));
    }
    Ok(Some(path))
}

fn root() -> io::Result<Option<&'static Path>> {
    static ROOT: OnceLock<Option<PathBuf>> = OnceLock::new();
    if ROOT.get().is_none() {
        let _ = ROOT.set(installed_root(&env::current_exe()?)?);
    }
    Ok(ROOT.get().unwrap().as_deref())
}

pub fn preferences() -> io::Result<PathBuf> {
    if let Some(dir) = root()? {
        return Ok(dir.to_owned());
    }
    env::var_os("LOCALAPPDATA")
        .map(|p| PathBuf::from(p).join("Glifo"))
        .ok_or_else(|| io::Error::other("LOCALAPPDATA indisponível"))
}

fn data(name: &str) -> io::Result<PathBuf> {
    Ok(match root()? {
        Some(dir) => dir.join(name),
        None => env::current_exe()?.with_file_name(name),
    })
}

pub fn wallpapers() -> io::Result<PathBuf> {
    data("Wallpapers")
}
pub fn presets() -> io::Result<PathBuf> {
    data("Presets")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn studio_and_mcp_share_the_selected_data_folder() {
        let root = env::temp_dir().join(format!("glifo-storage-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let marker = root.join("GL1F0.installed");
        let app = root.join("GL1F0-Studio.exe");
        assert!(installed_root(&app).unwrap().is_none());
        let dir = root.join("Minhas criações");
        fs::write(&marker, format!("\u{feff}{}\r\n", dir.display())).unwrap();
        for exe in [app.clone(), root.join("glifo-mcp.exe")] {
            assert_eq!(installed_root(&exe).unwrap().as_ref(), Some(&dir));
        }
        fs::write(&marker, "relative").unwrap();
        assert!(installed_root(&app).is_err());
        fs::remove_file(marker).unwrap();
        fs::remove_dir(root).unwrap();
    }
}
