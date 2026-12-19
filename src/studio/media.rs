use glifo::{clip::Clip, settings::CUSTOM};
use std::{
    fs, io,
    os::windows::{
        ffi::{OsStrExt, OsStringExt},
        process::CommandExt,
    },
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
};
use windows_sys::{
    Win32::{Foundation::HWND, UI::Controls::Dialogs::*},
    core::w,
};

pub struct Asset {
    pub name: String,
    pub id: usize,
    pub clip: Clip,
}

pub(super) fn folder() -> io::Result<PathBuf> {
    Ok(std::env::current_exe()?.with_file_name("Wallpapers"))
}

// Names are persistent keys. Library order can change without redirecting saved profiles.
pub(super) fn id(path: &Path) -> usize {
    let mut hash = 0xcbf29ce484222325u64;
    for c in path.file_name().unwrap_or_default().encode_wide() {
        hash = (hash ^ c as u64).wrapping_mul(0x100000001b3);
    }
    (hash as usize | CUSTOM).min(usize::MAX - 1)
}

impl Asset {
    pub(super) fn export(path: PathBuf, c: glifo::project::Composition) -> io::Result<Arc<Self>> {
        let clip = c.bake()?;
        clip.save(&path)?;
        Ok(Arc::new(Self {
            clip,
            id: id(&path),
            name: path.file_stem().unwrap().to_string_lossy().into_owned(),
        }))
    }
    fn read(path: &Path) -> io::Result<Self> {
        let clip = Clip::load(path)?;
        let name = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        Ok(Self {
            clip,
            name,
            id: id(path),
        })
    }

    pub fn saved(key: usize) -> Option<Arc<Self>> {
        if key < CUSTOM {
            return None;
        }
        let path = folder()
            .ok()?
            .read_dir()
            .ok()?
            .flatten()
            .map(|e| e.path())
            .find(|p| {
                p.extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("glifo"))
                    && id(p) == key
            })?;
        Self::read(&path).ok().map(Arc::new)
    }
    pub fn example() -> Option<Arc<Self>> {
        Self::read(&folder().ok()?.join("Gato orbital.glifo"))
            .ok()
            .map(Arc::new)
    }
}

pub(super) fn choose(hwnd: HWND, filter: &[u16], title: *const u16, dir: &Path) -> Option<PathBuf> {
    file_dialog(hwnd, filter, title, dir, false)
}
pub(super) fn save_json(hwnd: HWND, filter: &[u16], dir: &Path) -> Option<PathBuf> {
    file_dialog(hwnd, filter, w!("Salvar novo preset visual"), dir, true)
}
fn file_dialog(
    hwnd: HWND,
    filter: &[u16],
    title: *const u16,
    dir: &Path,
    save: bool,
) -> Option<PathBuf> {
    let mut path = vec![0u16; 32768];
    let initial: Vec<_> = dir.as_os_str().encode_wide().chain([0]).collect();
    let mut dialog = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: hwnd,
        lpstrFilter: filter.as_ptr(),
        lpstrTitle: title,
        lpstrFile: path.as_mut_ptr(),
        nMaxFile: path.len() as u32,
        lpstrInitialDir: initial.as_ptr(),
        lpstrDefExt: if save { w!("json") } else { std::ptr::null() },
        Flags: (if save { 0 } else { OFN_FILEMUSTEXIST })
            | OFN_PATHMUSTEXIST
            | OFN_NOCHANGEDIR
            | OFN_EXPLORER,
        ..Default::default()
    };
    // All strings are NUL terminated and owned for the synchronous modal dialog.
    if unsafe {
        if save {
            GetSaveFileNameW(&mut dialog)
        } else {
            GetOpenFileNameW(&mut dialog)
        }
    } == 0
    {
        return None;
    }
    let end = path.iter().position(|&n| n == 0)?;
    Some(std::ffi::OsString::from_wide(&path[..end]).into())
}

// Compare in bounded chunks, never holding a second decoded animation in memory.
pub(super) fn same_content(a: &Path, b: &Path) -> io::Result<bool> {
    use io::Read;
    let mut remaining = fs::metadata(a)?.len();
    if remaining != fs::metadata(b)?.len() {
        return Ok(false);
    }
    let (mut a, mut b) = (fs::File::open(a)?, fs::File::open(b)?);
    let (mut x, mut y) = ([0; 16384], [0; 16384]);
    while remaining > 0 {
        let n = remaining.min(x.len() as u64) as usize;
        a.read_exact(&mut x[..n])?;
        b.read_exact(&mut y[..n])?;
        if x[..n] != y[..n] {
            return Ok(false);
        }
        remaining -= n as u64;
    }
    Ok(true)
}

// The converter writes outside the collection. A failed or repeated conversion
// must not leave a card behind, even when another window refreshes the catalog.
struct Pending(PathBuf);
impl Drop for Pending {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
        let _ = fs::remove_dir(self.0.parent().unwrap());
    }
}

pub struct Import {
    source: PathBuf,
    recipe: Option<PathBuf>,
    folder: PathBuf,
}
impl Import {
    pub fn pick(hwnd: HWND, open: bool, style: bool) -> io::Result<Option<Self>> {
        let folder = folder()?;
        fs::create_dir_all(&folder)?;
        let (title, types) = if open {
            (
                w!("Abrir wallpaper"),
                "Wallpapers ASCII (*.glifo)\0*.glifo\0\0",
            )
        } else {
            (
                w!("Escolha uma imagem, animação ou vídeo"),
                "Imagens e vídeos\0*.gif;*.png;*.apng;*.jpg;*.jpeg;*.webp;*.mp4;*.mov;*.m4v;*.avi;*.wmv;*.webm\0\0",
            )
        };
        let filter: Vec<_> = types.encode_utf16().collect();
        let Some(source) = choose(hwnd, &filter, title, &folder) else {
            return Ok(None);
        };
        let recipe = if style {
            let filter: Vec<_> = "Receitas JSON\0*.json\0\0".encode_utf16().collect();
            let Some(path) = choose(
                hwnd,
                &filter,
                w!("Escolha o estilo em JSON"),
                folder.parent().unwrap(),
            ) else {
                return Ok(None);
            };
            Some(path)
        } else {
            None
        };
        Ok(Some(Self {
            source,
            recipe,
            folder,
        }))
    }
    pub fn run(self) -> io::Result<Arc<Asset>> {
        self.run_with(&std::env::current_exe()?.with_file_name("glifo-create.exe"))
    }
    fn run_with(self, exe: &Path) -> io::Result<Arc<Asset>> {
        let input = &self.source;
        let existing = input
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("glifo"));
        if existing {
            // The picker and current_exe may use different casing or path prefixes.
            // Use the on-disk spelling for the name-based monitor profile as well.
            let source = fs::canonicalize(input)?;
            let library = fs::canonicalize(&self.folder)?;
            if source.parent() == Some(library.as_path()) {
                return Asset::read(&source).map(Arc::new);
            }
        }
        let pending;
        let candidate = if existing {
            input
        } else {
            let dir = self.folder.join(format!(
                ".import-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos()
            ));
            fs::create_dir(&dir)?;
            pending = Pending(dir.join("output.glifo"));
            let out = &pending.0;
            let mut cmd = Command::new(exe);
            cmd.creation_flags(0x08000000).arg(input).arg(out);
            if let Some(style) = self.recipe {
                cmd.arg(style);
            }
            let result = cmd.output().map_err(|e| {
                io::Error::other(format!("Verifique glifo-create.exe ao lado do player. {e}"))
            })?;
            if !result.status.success() {
                return Err(io::Error::other(format!(
                    "Falha na conversão. {}",
                    String::from_utf8_lossy(&result.stderr)
                )));
            }
            out
        };
        let clip = Clip::load(candidate)?;
        let mut matches = Vec::new();
        for item in fs::read_dir(&self.folder)?.flatten() {
            let p = item.path();
            if p.extension()
                .is_some_and(|s| s.eq_ignore_ascii_case("glifo"))
                && item.file_type().is_ok_and(|t| t.is_file())
                && same_content(candidate, &p).unwrap_or(false)
            {
                matches.push(p);
            }
        }
        let name = input.file_stem().unwrap_or_default().to_string_lossy();
        let path = if let Some(p) = matches
            .into_iter()
            .min_by_key(|p| (p.file_name().unwrap().len(), p.clone()))
        {
            p
        } else {
            let mut out = self.folder.join(format!("{name}.glifo"));
            let mut n = 2;
            loop {
                // Publish completed conversions without rewriting the animation.
                // External .glifo files must remain independent of their source.
                if !existing && fs::hard_link(candidate, &out).is_ok() {
                    break out;
                }
                match clip.save(&out) {
                    Ok(()) => break out,
                    Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                        out = self.folder.join(format!("{name} ({n}).glifo"));
                        n += 1;
                    }
                    Err(e) => return Err(e),
                }
            }
        };
        Ok(Arc::new(Asset {
            name: path.file_stem().unwrap().to_string_lossy().into_owned(),
            id: id(&path),
            clip,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open(folder: &Path, source: PathBuf) -> Arc<Asset> {
        Import {
            source,
            recipe: None,
            folder: folder.into(),
        }
        .run()
        .unwrap()
    }

    fn write_clip(path: &Path, word: u32) {
        let mut clip = Clip::new(1, 1).unwrap();
        clip.push(100, &[word]).unwrap();
        clip.save(path).unwrap();
    }

    #[test]
    #[ignore = "requires the release build of glifo-create"]
    fn repeated_conversion_reuses_the_first_wallpaper() {
        let root = std::env::temp_dir().join(format!("glifo-convert-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let convert = || {
            Import {
                source: PathBuf::from("docs/Biblioteca.png"),
                recipe: None,
                folder: root.clone(),
            }
            .run_with(Path::new("target/release/glifo-create.exe"))
            .unwrap()
        };
        let first = convert();
        assert_eq!(first.id, convert().id);
        assert_eq!(root.read_dir().unwrap().count(), 1);
        fs::remove_file(root.join("Biblioteca.glifo")).unwrap();
        fs::remove_dir(root).unwrap();
    }

    #[test]
    fn opening_library_files_reuses_the_original_name_and_id() {
        let root = std::env::temp_dir().join(format!("glifo-open-{}", std::process::id()));
        let folder = root.join("Wallpapers");
        fs::create_dir_all(&folder).unwrap();
        let file = folder.join("Gato orbital (2).glifo");
        write_clip(&file, 0x40ffffff);
        for source in [
            file.clone(),
            root.join("wallpapers").join("Gato orbital (2).glifo"),
            fs::canonicalize(&file).unwrap(),
            folder.join("GATO ORBITAL (2).GLIFO"),
        ] {
            let asset = open(&folder, source);
            assert_eq!(asset.name, "Gato orbital (2)");
            assert_eq!(asset.id, id(&file));
            assert_eq!(folder.read_dir().unwrap().count(), 1);
        }
        fs::remove_file(file).unwrap();
        fs::remove_dir(folder).unwrap();
        fs::remove_dir(root).unwrap();
    }

    #[test]
    fn a_different_external_clip_with_the_same_name_keeps_both_files() {
        let root = std::env::temp_dir().join(format!("glifo-collision-{}", std::process::id()));
        let folder = root.join("Wallpapers");
        fs::create_dir_all(&folder).unwrap();
        let local = folder.join("Gato.glifo");
        let external = root.join("Gato.glifo");
        write_clip(&local, 0x40ffffff);
        write_clip(&external, 0x40ff8800);
        let before = fs::read(&local).unwrap();
        let asset = open(&folder, external.clone());
        let imported = folder.join("Gato (2).glifo");
        assert_eq!(asset.id, id(&imported));
        assert_eq!(fs::read(&local).unwrap(), before);
        assert_eq!(fs::read(&imported).unwrap(), fs::read(&external).unwrap());
        assert_eq!(open(&folder, imported.clone()).id, asset.id);
        assert_eq!(open(&folder, external.clone()).id, asset.id);
        let renamed = root.join("Outro nome.glifo");
        fs::copy(&external, &renamed).unwrap();
        assert_eq!(open(&folder, renamed.clone()).id, asset.id);
        fs::remove_file(renamed).unwrap();
        assert_eq!(folder.read_dir().unwrap().count(), 2);
        for file in [local, external, imported] {
            fs::remove_file(file).unwrap();
        }
        fs::remove_dir(folder).unwrap();
        fs::remove_dir(root).unwrap();
    }
}
