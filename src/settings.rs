use crate::{clip::Fit, scenes::SCENES, visual::Visual};
use std::{fs, io, path::PathBuf};

pub const FPS: [u32; 5] = [12, 15, 24, 30, 60];
pub const PITCH: [usize; 3] = [6, 9, 12];
pub const SPEED: [f32; 3] = [0.5, 1.0, 2.0];
const PROFILES: &str = if cfg!(feature = "lab") {
    "studio.txt"
} else {
    "v2.txt"
};
pub const CUSTOM: usize = 1 << 30;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Interaction {
    pub particles: bool,
    pub light: bool,
    pub ripple: bool,
    pub parallax: bool,
    pub clock: bool,
    pub cpu: bool,
    pub ram: bool,
    pub gpu: bool,
    pub corner: Corner,
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Corner {
    TopLeft,
    #[default]
    TopRight,
    BottomRight,
    BottomLeft,
}

impl Interaction {
    pub fn pointer(self) -> bool {
        self.light || self.ripple || self.parallax
    }
    pub fn indicators(self) -> bool {
        self.clock || self.cpu || self.ram || self.gpu
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Settings {
    pub fit: Fit,
    pub interaction: Interaction,
    pub visual: Visual,
    pub scene: usize,
    pub fps: usize,
    pub pitch: usize,
    pub speed: usize,
    pub auto_pause: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            fit: Fit::default(),
            interaction: Interaction::default(),
            visual: Visual::default(),
            scene: 0,
            fps: 2,
            pitch: 0,
            speed: 1,
            auto_pause: true,
        }
    }
}

impl Settings {
    pub fn uses_clip(&self) -> bool {
        self.scene >= CUSTOM
            || SCENES
                .get(self.scene)
                .is_some_and(|s| s.local_clip().is_some())
    }

    // Pairs of (FPS index, cell pitch index). Playback speed is independent.
    pub const PROFILES: [(usize, usize); 3] = [(0, 1), (2, 0), (4, 0)];
    /// Index into FPS, without changing the saved monitor preference.
    pub fn effective_fps(self, coverage: u32, adaptive: bool) -> usize {
        match (adaptive, coverage) {
            (true, 75..=100) => 0,
            (true, 50..=74) => self.fps.min(1),
            _ => self.fps,
        }
    }
    fn path() -> Option<PathBuf> {
        Some(
            PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
                .join("Glifo")
                .join("v1.txt"),
        )
    }
    fn parse(text: &str) -> Option<Self> {
        let (classic, appearance) = text.split_once('\t').unwrap_or((text, "{}"));
        let visual: Visual = serde_json::from_str(appearance).ok()?;
        if !visual.valid() {
            return None;
        }
        let mut values = classic.split_whitespace();
        let scene = values.next()?.parse::<usize>().ok()?;
        if (SCENES.len()..CUSTOM).contains(&scene) {
            return None;
        }
        let mut next = |limit: usize| values.next()?.parse::<usize>().ok().filter(|&n| n < limit);
        Some(Self {
            visual,
            scene,
            fps: next(FPS.len())?,
            pitch: next(PITCH.len())?,
            speed: next(SPEED.len())?,
            auto_pause: next(2)? == 1,
            interaction: serde_json::from_str(values.next().unwrap_or("{}")).ok()?,
            fit: *Fit::ALL.get(values.next().unwrap_or("0").parse::<usize>().ok()?)?,
        })
    }
    fn from_legacy(text: &str) -> Option<Self> {
        let mut cfg = Self::parse(text)?;
        // v1 stored positions in [12, 24, 30, 60].
        cfg.fps = *[0, 2, 3, 4].get(cfg.fps)?;
        Some(cfg)
    }
    fn load() -> Self {
        Self::path()
            .and_then(|p| fs::read_to_string(p).ok())
            .and_then(|s| Self::from_legacy(&s))
            .unwrap_or_default()
    }
    pub fn for_monitor(key: &str, primary: bool) -> Self {
        Self::saved(key).unwrap_or_else(|| {
            if primary && !cfg!(feature = "lab") {
                Self::load()
            } else {
                Self::default()
            }
        })
    }
    pub fn saved(key: &str) -> Option<Self> {
        let profiles = Self::path()
            .and_then(|p| fs::read_to_string(p.with_file_name(PROFILES)).ok())
            .unwrap_or_default();
        Self::lookup(&profiles, key)
    }

    fn lookup(profiles: &str, key: &str) -> Option<Self> {
        profiles.lines().find_map(|row| {
            let (id, cfg) = row.split_once('\t')?;
            if id == key { Self::parse(cfg) } else { None }
        })
    }

    fn encoded(self) -> String {
        let Self {
            fit,
            interaction,
            visual,
            scene,
            fps,
            pitch,
            speed,
            auto_pause,
        } = self;
        format!(
            "{scene} {fps} {pitch} {speed} {} {} {}\t{}",
            auto_pause as u8,
            serde_json::to_string(&interaction).unwrap(),
            fit as usize,
            serde_json::to_string(&visual).unwrap()
        )
    }

    fn update(self, profiles: &str, key: &str) -> String {
        let mut data = String::new();
        for row in profiles.lines() {
            if let Some((id, _)) = row.split_once('\t')
                && id != key
            {
                data.push_str(row);
                data.push('\n');
            }
        }
        data.push_str(&format!("{key}\t{}\n", self.encoded()));
        data
    }

    pub fn save_for(self, key: &str) -> io::Result<()> {
        let path = Self::path()
            .ok_or_else(|| io::Error::other("LOCALAPPDATA indisponível"))?
            .with_file_name(PROFILES);
        fs::create_dir_all(path.parent().unwrap())?;
        let profiles = match fs::read_to_string(&path) {
            Ok(data) => data,
            Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e),
        };
        let pending = path.with_extension("tmp");
        fs::write(&pending, self.update(&profiles, key))?;
        fs::rename(pending, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interaction_roundtrip_preserves_old_visual_profiles_and_screen_keys() {
        let old = Settings::parse("1 2 0 1 1\t{\"glow\":34}").unwrap();
        assert_eq!(old.interaction, Interaction::default());
        assert_eq!(old.fit, Fit::Contain);
        let mut edit = old;
        edit.fit = Fit::Cover;
        edit.interaction = Interaction {
            ripple: true,
            gpu: true,
            clock: true,
            corner: Corner::BottomLeft,
            ..Default::default()
        };
        let data = edit.update(&old.update("", "A"), "B");
        assert_eq!(Settings::lookup(&data, "A"), Some(old));
        assert_eq!(Settings::lookup(&data, "B"), Some(edit));
        assert_eq!(edit.visual.glow, 34);
        assert!(Settings::parse("1 2 0 1 1 {\"corner\":9}").is_none());
    }

    #[test]
    fn adaptive_rate_never_exceeds_the_selected_cap() {
        let fast = Settings {
            fps: 4,
            ..Default::default()
        };
        assert_eq!(
            [0, 49, 50, 74, 75, 99].map(|v| FPS[fast.effective_fps(v, true)]),
            [60, 60, 15, 15, 12, 12]
        );
        assert_eq!(fast.effective_fps(90, false), 4);
        assert_eq!(Settings { fps: 0, ..fast }.effective_fps(50, true), 0);
    }
    #[test]
    fn updates_are_scoped_to_the_display_and_preserve_disconnected_profiles() {
        let left = Settings {
            visual: Visual {
                brightness: 150,
                ..Default::default()
            },
            scene: 1,
            ..Default::default()
        };
        let right = Settings {
            scene: 4,
            fps: 3,
            auto_pause: false,
            ..Default::default()
        };
        let data = right.update(&left.update("", "screen1"), "screen10");
        assert_eq!(Settings::lookup(&data, "screen1"), Some(left));
        let changed = Settings::default().update(&data, "screen1");
        assert_eq!(Settings::lookup(&changed, "screen10"), Some(right));
        assert_eq!(
            Settings::lookup(&changed, "screen1"),
            Some(Settings::default())
        );
        assert_eq!(Settings::lookup(&changed, "screen"), None);
        assert_eq!(changed.lines().count(), 2);
    }
    #[test]
    fn validates_every_index_before_loading() {
        assert_eq!(Settings::parse("0 2 0 1 1"), Some(Settings::default()));
        for (index, fps) in [12, 24, 30, 60].iter().enumerate() {
            let cfg = Settings::from_legacy(&format!("0 {index} 0 1 1")).unwrap();
            assert_eq!(FPS[cfg.fps], *fps);
        }
        assert!(Settings::from_legacy("0 4 0 1 1").is_none());
        for scene in 0..SCENES.len() {
            assert_eq!(
                Settings::parse(&format!("{scene} 0 0 0 0")).unwrap().scene,
                scene
            );
        }
        assert!(Settings::parse(&format!("{} 0 0 0 0", SCENES.len())).is_none());
        for bad in [
            "",
            "0 5 0 0 0",
            "0 0 3 0 0",
            "0 0 0 3 0",
            "0 0 0 0 2",
            "-1 2 0 1 0",
        ] {
            assert!(Settings::parse(bad).is_none());
        }
    }
}
