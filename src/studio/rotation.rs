mod controls;
use super::*;
pub use controls::{Command, ROWS};
use glifo::playlist::{Clock, Mode, Playlist};
use std::{collections::BTreeMap, fs, io, path::PathBuf};
use windows_sys::Win32::{Foundation::SYSTEMTIME, System::SystemInformation::GetLocalTime};

pub(super) fn minute() -> u16 {
    let mut t = SYSTEMTIME::default();
    unsafe { GetLocalTime(&mut t) };
    t.wHour * 60 + t.wMinute
}

fn path() -> io::Result<PathBuf> {
    Ok(
        daily::Daily::path()?.with_file_name(if cfg!(feature = "lab") {
            "studio-playlists.json"
        } else {
            "playlists.json"
        }),
    )
}

type Lists = BTreeMap<String, Playlist>;
fn read(path: &std::path::Path) -> io::Result<Lists> {
    match fs::read(path) {
        Ok(data) => Ok(serde_json::from_slice(&data)?),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Lists::new()),
        Err(e) => Err(e),
    }
}
fn write(path: &std::path::Path, key: &str, list: &Playlist) -> io::Result<()> {
    let mut lists = read(path)?;
    lists.insert(key.to_owned(), list.clone());
    fs::create_dir_all(path.parent().unwrap())?;
    let temp = path.with_extension("tmp");
    fs::write(&temp, serde_json::to_vec_pretty(&lists)?)?;
    fs::rename(temp, path)
}

type Pick = (usize, Option<Arc<Asset>>);
fn resolve(ids: Vec<usize>, cached: Option<Arc<Asset>>) -> Option<Pick> {
    ids.into_iter().find_map(|id| {
        if id < SCENES.len() {
            return Some((id, None));
        }
        cached
            .as_ref()
            .filter(|a| a.id == id)
            .cloned()
            .or_else(|| Asset::saved(id))
            .map(|a| (id, Some(a)))
    })
}

#[derive(Default)]
pub struct Rotation {
    pub page: usize,
    pub typing: Option<(usize, String)>,
    pub(super) following: bool,
    force: bool,
    saved_enabled: bool,
    pub list: Playlist,
    clock: Clock,
    pending: Option<mpsc::Receiver<Option<Pick>>>,
    pub missing: bool,
}

impl Rotation {
    pub(super) fn freeze(&mut self) {
        self.clock.due(Instant::now(), &self.list, 0, true);
    }
    pub(super) fn load(key: &str) -> Self {
        let mut list = path()
            .and_then(|p| read(&p))
            .ok()
            .and_then(|mut l| l.remove(key))
            .unwrap_or_default();
        list.normalize();
        Self {
            saved_enabled: list.enabled,
            list,
            ..Self::default()
        }
    }
    pub(super) fn save(&self, key: &str) -> io::Result<()> {
        write(&path()?, key, &self.list)
    }
    pub(super) fn stop(&mut self, key: &str) -> io::Result<()> {
        self.pending = None;
        self.missing = false;
        self.force = false;
        if std::mem::take(&mut self.list.enabled) || self.saved_enabled {
            self.save(key)?;
            self.saved_enabled = false;
        }
        Ok(())
    }
    fn choices(&self, current: Option<usize>, time: u16) -> Vec<usize> {
        use std::hash::{BuildHasher, RandomState};
        let seed = if self.list.mode == Mode::Shuffle {
            RandomState::new().hash_one(time)
        } else {
            0
        };
        self.list.candidates(current, time, seed)
    }
    fn reset(&mut self, time: u16) {
        self.pending = None;
        self.missing = false;
        self.force = false;
        self.clock.reset(Instant::now(), &self.list, time);
    }
    fn poll(&mut self, now: Instant, time: u16, paused: bool, player: &Player) -> Option<Pick> {
        if !self.list.enabled {
            return None;
        }
        let due = self.clock.due(now, &self.list, time, paused);
        if paused {
            return None;
        }
        if due || self.force {
            self.force = false;
            self.missing = false;
            self.clock.reset(now, &self.list, time);
            self.pending = None;
            let ids = self.choices(Some(player.settings.scene), time);
            let &first = ids.first()?;
            if first == player.settings.scene {
                return None;
            }
            if first < SCENES.len() {
                return Some((first, None));
            }
            // Only a file change needs a worker. Keep both screens rendering during I/O.
            let (tx, rx) = mpsc::channel();
            let cached = player.asset.clone();
            match std::thread::Builder::new().spawn(move || {
                let _ = tx.send(resolve(ids, cached));
            }) {
                Ok(_) => self.pending = Some(rx),
                Err(_) => self.missing = true,
            }
        }
        let result = match self.pending.as_ref()?.try_recv() {
            Err(mpsc::TryRecvError::Empty) => return None,
            Err(_) => None,
            Ok(result) => result,
        };
        self.pending = None;
        self.missing = result.is_none();
        result
    }
}

impl Player {
    pub(super) fn advance(
        &mut self,
        cfg: Settings,
        asset: &Option<Arc<Asset>>,
        style: glifo::playlist::Transition,
    ) {
        let blend = self.settings.scene != cfg.scene && cfg.pitch == self.settings.pitch;
        self.select(cfg, asset);
        if blend {
            self.effects.transition(&self.frame, style);
        }
    }
}

impl Screen {
    pub(super) fn restore_list(&mut self) -> bool {
        let time = minute();
        let Some((scene, asset)) = resolve(self.rotation.choices(None, time), self.asset.clone())
        else {
            self.rotation.missing = true;
            return false;
        };
        self.rotation.following = true;
        self.preview_track(scene, asset);
        self.rotation.reset(time);
        true
    }
    fn preview_track(&mut self, scene: usize, asset: Option<Arc<Asset>>) {
        self.draft.scene = scene;
        self.asset = asset;
        if scene < SCENES.len() {
            self.page = scene / PAGE_SIZE;
        }
    }
    pub(super) fn rotate(&mut self, now: Instant) -> bool {
        if !self.rotation.list.enabled {
            return false;
        }
        let Some(wall) = &mut self.wallpaper else {
            return false;
        };
        let time = if self.rotation.list.mode == Mode::Schedule {
            minute()
        } else {
            0
        };
        let was_missing = self.rotation.missing;
        let Some((scene, asset)) =
            self.rotation
                .poll(now, time, self.paused || self.sleeping, &wall.player)
        else {
            return self.rotation.missing != was_missing;
        };
        if scene == wall.applied.scene {
            return false;
        }
        let follow = self.rotation.following;
        wall.applied.scene = scene;
        wall.player
            .advance(wall.applied, &asset, self.rotation.list.transition);
        if follow {
            self.preview_track(scene, asset);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn persistence_preserves_disconnected_displays_and_corrupt_files() {
        let p = std::env::temp_dir().join(format!("glifo-playlists-{}.json", std::process::id()));
        let mut list = Playlist::default();
        list.add(0, "A");
        write(&p, "A", &list).unwrap();
        list.add(2, "C");
        write(&p, "B", &list).unwrap();
        let data = read(&p).unwrap();
        assert_eq!(data["A"].tracks.len(), 1);
        assert_eq!(data["B"], list);
        fs::write(&p, b"broken").unwrap();
        assert!(write(&p, "B", &list).is_err());
        assert_eq!(fs::read(&p).unwrap(), b"broken");
        fs::remove_file(p).unwrap();
    }
    #[test]
    fn missing_media_falls_back_without_using_invalid_scene_indices() {
        assert_eq!(
            resolve(vec![usize::MAX, SCENES.len(), 4], None).unwrap().0,
            4
        );
        assert!(resolve(vec![usize::MAX], None).is_none());
    }
    #[test]
    fn static_media_finishes_its_transition_and_goes_back_to_sleep() {
        let mut clip = glifo::clip::Clip::new(1, 1).unwrap();
        clip.push(1000, &[0x40ff0000]).unwrap();
        let cfg = Settings {
            scene: glifo::settings::CUSTOM,
            ..Default::default()
        };
        let asset = Some(Arc::new(Asset {
            name: "photo".to_owned(),
            clip,
            id: cfg.scene,
        }));
        let mut player = Player::new(Settings::default(), 192, 108);
        assert!(player.tick(Instant::now(), false));
        player.advance(cfg, &asset, glifo::playlist::Transition::Wipe);
        let now = Instant::now();
        assert!(player.tick(now, false));
        assert!(player.tick(now + Duration::from_millis(300), false));
        assert!(player.effects.transitioning());
        assert!(player.tick(now + Duration::from_millis(650), false));
        assert!(!player.effects.transitioning());
        assert!(!player.tick(now + Duration::from_secs(1), false));
        assert!(player.next >= now + Duration::from_secs(60));
    }

    #[test]
    fn restoring_the_playlist_skips_missing_files_and_keeps_monitor_style() {
        let mut d = crate::studio::tests::two_displays();
        let s = &mut d.screens[1];
        s.rotation.list.add(usize::MAX, "missing");
        s.rotation.list.add(12, "DNA");
        s.rotation.list.enabled = true;
        s.draft.pitch = 2;
        d.daily.restore = true;
        d.daily.remember(&s.monitor.key, true);
        s.restore(&d.daily);
        assert_eq!(s.retry.as_ref().unwrap().cfg.scene, 12);
        assert_eq!(s.draft.pitch, 2);
        assert_eq!(s.page, 2);
        assert!(!d.screens[0].reconnecting());
    }

    #[test]
    fn inactive_and_covered_screens_never_rotate() {
        let mut r = Rotation::default();
        let p = Player::new(Settings::default(), 192, 108);
        r.list.add(0, "A");
        r.list.add(1, "B");
        let now = Instant::now();
        r.clock.reset(now, &r.list, 0);
        let later = now + Duration::from_secs(30);
        assert!(r.poll(later, 0, false, &p).is_none());
        r.list.enabled = true;
        assert!(r.poll(later, 0, true, &p).is_none());
        assert!(r.poll(later, 0, false, &p).is_none());
        assert_eq!(
            r.poll(later + Duration::from_secs(15), 0, false, &p)
                .unwrap()
                .0,
            1
        );
    }
}
