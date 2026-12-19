use super::{Composition, Project, invalid, local_file};
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

pub const LIVE: &str = "Studio.glifo-project";
const LIMIT: u64 = 1024 * 1024;

fn read(path: &Path) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)?.take(LIMIT + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > LIMIT {
        return Err(invalid("Projeto maior que 1 MiB"));
    }
    Ok(bytes)
}
fn live(folder: &Path) -> io::Result<Option<Vec<u8>>> {
    match read(&local_file(folder, LIVE)?) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        result => result.map(Some),
    }
}

pub fn read_project(path: &Path) -> io::Result<Project> {
    Ok(serde_json::from_slice(&read(path)?)?)
}

pub struct Session {
    folder: PathBuf,
    bytes: Option<Vec<u8>>,
    composition: Composition,
}
impl Session {
    /// Bind a preview request to both this installation and this exact draft.
    pub fn fingerprint(&self) -> isize {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut hash = DefaultHasher::new();
        self.folder.hash(&mut hash);
        self.bytes.hash(&mut hash);
        hash.finish() as isize
    }
    pub fn open(folder: PathBuf) -> io::Result<Self> {
        fs::create_dir_all(&folder)?;
        let mut session = Self {
            folder,
            bytes: None,
            composition: Composition::default(),
        };
        session.sync()?;
        Ok(session)
    }
    pub fn folder(&self) -> &Path {
        &self.folder
    }
    pub fn project(&self) -> &Project {
        self.composition.project()
    }
    pub fn composition(&self) -> &Composition {
        &self.composition
    }
    pub fn sync(&mut self) -> io::Result<bool> {
        let current = live(&self.folder)?;
        if current == self.bytes {
            return Ok(false);
        }
        let project = match &current {
            Some(bytes) => serde_json::from_slice(bytes)?,
            None => Project::default(),
        };
        self.composition.load(&self.folder, project)?;
        self.bytes = current;
        Ok(true)
    }
    pub fn commit(&mut self, project: Project) -> io::Result<()> {
        let mut next = self.composition.clone();
        next.load(&self.folder, project)?;
        let bytes = serde_json::to_vec_pretty(next.project())?;
        if bytes.len() as u64 > LIMIT {
            return Err(invalid("Projeto maior que 1 MiB"));
        }
        // Both writers hold this OS lock only for compare + replace. A crash releases it.
        let guard = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(local_file(&self.folder, "Studio.lock")?)?;
        guard
            .try_lock()
            .map_err(|_| invalid("Projeto ocupado. Tente novamente."))?;
        if self.bytes != live(&self.folder)? {
            return Err(invalid(
                "O projeto mudou em outro editor. Atualize antes de editar.",
            ));
        }
        let temp = self.folder.join(format!(
            ".studio-{}-{}.tmp",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        let mut f = File::create_new(&temp)?;
        let result = f.write_all(&bytes).and_then(|_| {
            drop(f);
            fs::rename(&temp, self.folder.join(LIVE))
        });
        if let Err(e) = result {
            let _ = fs::remove_file(temp);
            return Err(e);
        }
        self.bytes = Some(bytes);
        self.composition = next;
        Ok(())
    }
    pub fn snapshot(&self, name: &str) -> io::Result<()> {
        if !name.ends_with(".glifo-project") || name.eq_ignore_ascii_case(LIVE) {
            return Err(invalid("Use um nome novo com a extensão .glifo-project"));
        }
        let bytes = serde_json::to_vec_pretty(self.project())?;
        File::create_new(local_file(&self.folder, name)?)?.write_all(&bytes)
    }
    pub fn next_name(&self, extension: &str) -> String {
        for i in 1.. {
            let n = format!("Projeto {i:02}.{extension}");
            if !self.folder.join(&n).exists() {
                return n;
            }
        }
        unreachable!()
    }
}

#[test]
fn stale_editor_cannot_overwrite_external_edits() {
    let dir = std::env::temp_dir().join(format!("glifo-session-{}", std::process::id()));
    let mut a = Session::open(dir.clone()).unwrap();
    let mut b = Session::open(dir.clone()).unwrap();
    a.commit(Project {
        duration_ms: 5000,
        ..Default::default()
    })
    .unwrap();
    assert!(b.commit(Project::default()).is_err());
    assert!(b.sync().unwrap());
    assert_eq!(b.project(), a.project());
    b.commit(Project::default()).unwrap();
    assert!(a.sync().unwrap());
    let name = a.next_name("glifo-project");
    a.snapshot(&name).unwrap();
    assert!(b.snapshot(&name).is_err());
    for n in [LIVE, "Studio.lock", &name] {
        fs::remove_file(dir.join(n)).unwrap()
    }
    fs::remove_dir(dir).unwrap()
}
