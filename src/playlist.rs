//! Per-display playlist metadata. Clips and frame buffers never live here.
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

pub const INTERVALS: [u64; 6] = [15, 60, 300, 900, 1800, 3600];
pub const LIMIT: usize = 64;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    #[default]
    Order,
    Shuffle,
    Schedule,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Transition {
    Cut,
    #[default]
    Dissolve,
    Wipe,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Track {
    pub scene: usize,
    pub name: String,
    pub minute: u16,
    pub favorite: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Playlist {
    pub tracks: Vec<Track>,
    pub mode: Mode,
    pub transition: Transition,
    pub favorites_only: bool,
    pub interval: usize,
    pub enabled: bool,
}

impl Playlist {
    pub fn normalize(&mut self) {
        self.interval = self.interval.min(INTERVALS.len() - 1);
        let mut clean = Self::default();
        for t in self.tracks.drain(..).take(LIMIT) {
            if let Some(i) = clean.add(t.scene, &t.name) {
                clean.tracks[i].favorite = t.favorite;
                clean.set_time(i, t.minute);
            }
        }
        self.tracks = clean.tracks;
        if !self.tracks.iter().any(|t| t.favorite) {
            self.favorites_only = false;
        }
        self.enabled &= !self.tracks.is_empty();
    }
    pub fn index(&self, scene: usize) -> Option<usize> {
        self.tracks.iter().position(|t| t.scene == scene)
    }
    pub fn add(&mut self, scene: usize, name: &str) -> Option<usize> {
        if self.tracks.len() >= LIMIT || self.index(scene).is_some() {
            return None;
        }
        let i = self.tracks.len();
        let mut minute = (i as u16 * 180) % 1440;
        while self.tracks.iter().any(|t| t.minute == minute) {
            minute = (minute + 15) % 1440;
        }
        self.tracks.push(Track {
            scene,
            name: name.chars().take(96).collect(),
            minute,
            favorite: false,
        });
        Some(i)
    }
    pub fn set_time(&mut self, index: usize, minute: u16) -> bool {
        if minute >= 1440
            || index >= self.tracks.len()
            || self
                .tracks
                .iter()
                .enumerate()
                .any(|(i, t)| i != index && t.minute == minute)
        {
            return false;
        }
        self.tracks[index].minute = minute;
        true
    }
    fn eligible(&self) -> impl Iterator<Item = &Track> {
        self.tracks
            .iter()
            .filter(|t| !self.favorites_only || t.favorite)
    }
    pub fn scheduled(&self, minute: u16) -> Option<usize> {
        self.eligible()
            .min_by_key(|t| (minute + 1440 - t.minute) % 1440)
            .map(|t| t.scene)
    }
    /// Called only at a change. Try other entries if a file has gone missing.
    pub fn candidates(&self, current: Option<usize>, minute: u16, random: u64) -> Vec<usize> {
        let mut tracks: Vec<_> = self.eligible().collect();
        if tracks.is_empty() {
            return vec![];
        }
        if self.mode == Mode::Schedule {
            tracks.sort_unstable_by_key(|t| (minute + 1440 - t.minute) % 1440);
        } else {
            let len = tracks.len();
            let start = tracks
                .iter()
                .position(|t| Some(t.scene) == current)
                .map_or(0, |i| (i + 1) % len);
            tracks.rotate_left(start);
            if self.mode == Mode::Shuffle {
                let n = len
                    - usize::from(current.is_some() && tracks.last().map(|t| t.scene) == current);
                if n > 1 {
                    tracks[..n].rotate_left((random % n as u64) as usize);
                }
            }
        }
        tracks.into_iter().map(|t| t.scene).collect()
    }
}

/// Monotonic intervals freeze while covered. Schedules follow the local clock.
#[derive(Default)]
pub struct Clock {
    last: Option<Instant>,
    elapsed: Duration,
    slot: Option<usize>,
}
impl Clock {
    pub fn reset(&mut self, now: Instant, list: &Playlist, minute: u16) {
        self.last = Some(now);
        self.elapsed = Duration::ZERO;
        self.slot = list.scheduled(minute);
    }
    pub fn due(&mut self, now: Instant, list: &Playlist, minute: u16, paused: bool) -> bool {
        if paused {
            self.last = None;
            return false;
        }
        let last = self.last.replace(now).unwrap_or(now);
        if list.mode == Mode::Schedule {
            let slot = list.scheduled(minute);
            return std::mem::replace(&mut self.slot, slot) != slot;
        }
        self.elapsed += now.saturating_duration_since(last);
        if self.elapsed >= Duration::from_secs(INTERVALS[list.interval]) {
            self.elapsed = Duration::ZERO;
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn list() -> Playlist {
        let mut p = Playlist::default();
        for i in 0..3 {
            p.add(i, "scene").unwrap();
        }
        p
    }
    #[test]
    fn order_favorites_and_shuffle_never_repeat_when_possible() {
        let mut p = list();
        assert_eq!(p.candidates(Some(2), 0, 0), [0, 1, 2]);
        p.mode = Mode::Shuffle;
        for i in 0..3 {
            for seed in 0..16 {
                assert_ne!(p.candidates(Some(i), 0, seed)[0], i);
            }
        }
        p.tracks[1].favorite = true;
        p.favorites_only = true;
        assert_eq!(p.candidates(Some(1), 0, 0), [1]);
    }
    #[test]
    fn schedule_wraps_midnight_and_catches_up_after_sleep() {
        let mut p = list();
        p.mode = Mode::Schedule;
        assert!(p.set_time(0, 1350));
        assert!(!p.set_time(1, 1350));
        assert_eq!(p.candidates(None, 60, 0), [0, 2, 1]);
        let mut c = Clock::default();
        let now = Instant::now();
        c.reset(now, &p, 1439);
        assert!(!c.due(now, &p, 0, false));
        assert!(!c.due(now, &p, 180, true));
        assert!(c.due(now, &p, 360, false));
        assert!(!c.due(now, &p, 361, false));
        assert!(c.due(now, &p, 350, false));
    }
    #[test]
    fn intervals_freeze_without_accumulating_a_burst() {
        let p = list();
        let mut c = Clock::default();
        let at = Duration::from_secs;
        let now = Instant::now();
        c.reset(now, &p, 0);
        for (sec, paused, due) in [
            (10, false, false),
            (11, true, false),
            (200, false, false),
            (205, false, true),
            (500, false, true),
            (501, false, false),
        ] {
            assert_eq!(c.due(now + at(sec), &p, 0, paused), due);
        }
    }
    #[test]
    fn saved_data_is_bounded_and_keeps_media_ids() {
        let mut p = list();
        p.add(usize::MAX - 1, "media").unwrap();
        p.tracks.push(p.tracks[0].clone());
        p.interval = 123;
        let mut saved: Playlist = serde_json::from_slice(&serde_json::to_vec(&p).unwrap()).unwrap();
        saved.normalize();
        assert_eq!(saved.index(usize::MAX - 1), Some(3));
        assert_eq!(saved.interval, 5);
        assert_eq!(saved.tracks.len(), 4);
        for i in 10..100 {
            saved.add(i, "scene");
        }
        assert_eq!(saved.tracks.len(), LIMIT);
    }
}
