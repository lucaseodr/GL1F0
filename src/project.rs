//! Editable recipes are small. Decoded clips are immutable and shared by preview and export.
mod session;
use crate::{
    Frame,
    clip::{Clip, GLYPHS, render_words},
};
use serde::{Deserialize, Serialize};
pub use session::{LIVE, Session, read_project};
use std::{
    collections::HashMap,
    io,
    path::{Path, PathBuf},
    sync::Arc,
};

pub const WIDTH: usize = 320;
pub const HEIGHT: usize = 120;
pub const MAX_LAYERS: usize = 12;
pub const MAX_MS: u32 = 14000;
#[cfg(windows)]
pub const PREPARE_MONITOR: u32 = windows_sys::Win32::UI::WindowsAndMessaging::WM_APP + 8;
#[cfg(windows)]
pub const STUDIO_CLASS: *const u16 = if cfg!(feature = "lab") {
    windows_sys::core::w!("Glifo.Studio.Lab.Editor")
} else {
    windows_sys::core::w!("Glifo.Studio")
};
pub(crate) fn invalid(msg: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg)
}

#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Clip,
    Stars,
    Particles,
    Text,
    Drawing,
}
#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Effect {
    #[default]
    None,
    Float,
    Pulse,
}
#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct Pose {
    pub x: i32,
    pub y: i32,
    pub scale: i32,
    pub opacity: i32,
}
impl Default for Pose {
    fn default() -> Self {
        Self {
            x: 0,
            y: 0,
            scale: 100,
            opacity: 100,
        }
    }
}
impl Pose {
    fn valid(self) -> bool {
        (-320..=320).contains(&self.x)
            && (-120..=120).contains(&self.y)
            && (10..=300).contains(&self.scale)
            && (0..=100).contains(&self.opacity)
    }
}
#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Key {
    pub ms: u32,
    pub pose: Pose,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct Layer {
    pub kind: Kind,
    pub source: String,
    pub pose: Pose,
    pub color: u32,
    pub visible: bool,
    pub effect: Effect,
    pub keys: Vec<Key>,
}
impl Default for Layer {
    fn default() -> Self {
        Self {
            kind: Kind::Stars,
            source: String::new(),
            pose: Pose::default(),
            color: 0xffffff,
            visible: true,
            effect: Effect::None,
            keys: vec![],
        }
    }
}
impl Layer {
    pub fn at(&self, ms: u32, duration: u32) -> Pose {
        let mut last = Key {
            ms: 0,
            pose: self.pose,
        };
        for next in self.keys.iter().copied().chain([Key {
            ms: duration,
            pose: self.pose,
        }]) {
            if ms < next.ms {
                let lerp = |a: i32, b: i32| {
                    a + (b - a) * (ms - last.ms) as i32 / (next.ms - last.ms) as i32
                };
                let (a, b) = (last.pose, next.pose);
                return Pose {
                    x: lerp(a.x, b.x),
                    y: lerp(a.y, b.y),
                    scale: lerp(a.scale, b.scale),
                    opacity: lerp(a.opacity, b.opacity),
                };
            }
            last = next;
        }
        last.pose
    }
    pub fn set_key(&mut self, ms: u32, pose: Pose) {
        if ms == 0 {
            self.pose = pose;
            return;
        }
        match self.keys.binary_search_by_key(&ms, |k| k.ms) {
            Ok(i) => self.keys[i].pose = pose,
            Err(i) => self.keys.insert(i, Key { ms, pose }),
        }
    }
}
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub version: u32,
    pub duration_ms: u32,
    pub layers: Vec<Layer>,
}
impl Default for Project {
    fn default() -> Self {
        Self {
            version: 1,
            duration_ms: 6000,
            layers: vec![],
        }
    }
}

pub fn local_file(folder: &Path, name: &str) -> io::Result<PathBuf> {
    if name.is_empty()
        || name.len() > 240
        || name.starts_with('.')
        || name.ends_with([' ', '.'])
        || name.contains(['/', '\\', ':', '?', '*', '"', '<', '>', '|'])
        || name.chars().any(char::is_control)
    {
        return Err(invalid("Use apenas o nome do arquivo na pasta Wallpapers"));
    }
    let base = name.split('.').next().unwrap().trim().to_ascii_uppercase();
    if matches!(
        base.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || base.starts_with("COM") && base.len() == 4
        || base.starts_with("LPT") && base.len() == 4
    {
        return Err(invalid("Nome reservado"));
    }
    let file = folder.join(name);
    if let Ok(m) = file.symlink_metadata()
        && !m.is_file()
    {
        return Err(invalid("Selecione um arquivo regular"));
    }
    Ok(file)
}

impl Project {
    pub fn validate(&self) -> io::Result<()> {
        if self.version != 1
            || !(100..=MAX_MS).contains(&self.duration_ms)
            || self.layers.len() > MAX_LAYERS
        {
            return Err(invalid("Projeto v1 • 100 a 14000 ms • até 12 camadas"));
        }
        for l in &self.layers {
            if !l.pose.valid()
                || l.keys.len() > 64
                || l.color > 0xffffff
                || l.keys
                    .iter()
                    .any(|k| !k.pose.valid() || k.ms == 0 || k.ms >= self.duration_ms)
                || l.keys.windows(2).any(|k| k[0].ms >= k[1].ms)
            {
                return Err(invalid(
                    "Posição, escala, opacidade, cor ou quadros-chave inválidos",
                ));
            }
            let ok = match l.kind {
                Kind::Text => {
                    l.source.len() <= 52
                        && l.source
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b" .-+*#@".contains(&b))
                }
                Kind::Drawing => {
                    l.source.lines().count() <= HEIGHT
                        && l.source
                            .lines()
                            .all(|s| s.len() <= WIDTH && s.bytes().all(|b| GLYPHS.contains(&b)))
                }
                Kind::Clip => l.source.to_ascii_lowercase().ends_with(".glifo"),
                _ => l.source.is_empty(),
            };
            if !ok {
                return Err(invalid("Conteúdo inválido para esta camada"));
            }
        }
        Ok(())
    }
}

#[derive(Clone, Default)]
pub struct Composition {
    project: Project,
    clips: HashMap<String, Arc<Clip>>,
}
impl Composition {
    pub fn project(&self) -> &Project {
        &self.project
    }
    pub fn load(&mut self, folder: &Path, project: Project) -> io::Result<()> {
        project.validate()?;
        let mut clips = HashMap::new();
        let mut bytes = 0;
        for layer in &project.layers {
            if layer.kind != Kind::Clip || clips.contains_key(&layer.source) {
                continue;
            }
            let path = local_file(folder, &layer.source)?;
            let clip = match self.clips.get(&layer.source) {
                Some(c) => c.clone(),
                None => Arc::new(
                    Clip::load(&path).map_err(|e| invalid(&format!("{} • {e}", layer.source)))?,
                ),
            };
            let (w, h) = clip.size();
            bytes += w * h * clip.count() * 4;
            if bytes > 128 * 1024 * 1024 {
                return Err(invalid("Limite de 128 MiB de mídias por projeto"));
            }
            clips.insert(layer.source.clone(), clip);
        }
        self.clips = clips;
        self.project = project;
        Ok(())
    }
    pub fn render(&self, ms: u32, grid: &mut Vec<u32>) {
        grid.clear();
        grid.resize(WIDTH * HEIGHT, 0x20000000);
        let duration = self.project.duration_ms;
        let ms = ms % duration;
        let phase = ms as f32 / duration as f32 * std::f32::consts::TAU;
        for l in self.project.layers.iter().filter(|l| l.visible) {
            let mut p = l.at(ms, duration);
            match l.effect {
                Effect::None => (),
                Effect::Float => p.y += (phase.sin() * 6.).round() as i32,
                Effect::Pulse => {
                    p.opacity = (p.opacity as f32 * (0.75 + 0.25 * phase.cos())).round() as i32
                }
            }
            if p.opacity == 0 {
                continue;
            }
            let mut canvas = Canvas {
                grid,
                p,
                tint: l.color,
            };
            match l.kind {
                Kind::Clip => {
                    let clip = &self.clips[&l.source];
                    let (w, h) = clip.size();
                    let words = clip.words(clip.index(ms as u64)).unwrap();
                    canvas.stamp(w, h, |x, y| words[y * w + x]);
                }
                Kind::Text => {
                    let bytes = l.source.as_bytes();
                    canvas.stamp(bytes.len() * 12, 7, |x, y| {
                        if letter(bytes[x / 12])[y] & (32 >> (x % 12 / 2)) != 0 {
                            0x23ffffff
                        } else {
                            0
                        }
                    });
                }
                Kind::Drawing => {
                    let rows: Vec<_> = l.source.lines().map(str::as_bytes).collect();
                    let w = rows.iter().map(|s| s.len()).max().unwrap_or(0);
                    canvas.stamp(w, rows.len(), |x, y| {
                        rows[y].get(x).map_or(0, |&b| ((b as u32) << 24) | 0xffffff)
                    });
                }
                Kind::Stars | Kind::Particles => {
                    let stars = l.kind == Kind::Stars;
                    let mut seed = 123456789u32;
                    for i in 0..if stars { 420 } else { 125 } {
                        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                        let x = (seed >> 16) as i32 % 320;
                        let y = (seed & 65535) as i32 % 120;
                        let t = phase * (1 + i % 3) as f32 + i as f32;
                        let v = (153. + 100. * t.sin()) as u32;
                        let (x, y, b) = if stars {
                            (x, y, if v > 246 { b'+' } else { b'.' })
                        } else {
                            (
                                x + (t.sin() * 7.) as i32,
                                (y - (ms * 120 / duration) as i32).rem_euclid(120),
                                b"*xo+"[i % 4],
                            )
                        };
                        canvas.put(
                            160 + p.x + (x - 160) * p.scale / 100,
                            60 + p.y + (y - 60) * p.scale / 100,
                            ((b as u32) << 24) | (v * 0x010101),
                        );
                    }
                }
            }
        }
    }
    pub fn preview(&self, ms: u32, grid: &mut Vec<u32>, frame: &mut Frame) {
        self.render(ms, grid);
        render_words(WIDTH, HEIGHT, grid, frame)
    }
    pub fn bake(&self) -> io::Result<Clip> {
        let mut clip = Clip::new(WIDTH, HEIGHT)?;
        let mut grid = Vec::new();
        let duration = self.project.duration_ms;
        let animated = self.project.layers.iter().filter(|l| l.visible).any(|l| {
            !l.keys.is_empty()
                || l.effect != Effect::None
                || matches!(l.kind, Kind::Stars | Kind::Particles)
                || self.clips.get(&l.source).is_some_and(|c| c.count() > 1)
        });
        // GIF delays often alternate between 30 and 40 ms. Sampling them on a
        // uniform 30 Hz clock skips frames even when the total duration matches.
        if let Some(source) = self
            .project
            .layers
            .iter()
            .filter(|l| l.visible && l.kind == Kind::Clip)
            .filter_map(|l| self.clips.get(&l.source))
            .find(|c| c.duration() == duration && c.count() > 1 && c.count() <= 420)
        {
            let mut time = 0;
            let mut spare = 420 - source.count() as u32;
            for i in 0..source.count() {
                let delay = source.delay(i);
                // Preserve source transitions and keep independent effects moving
                // during slow frames without exhausting the clip size budget.
                let parts = ((delay + 16) / 33).clamp(1, 1 + spare);
                spare -= parts - 1;
                for part in 0..parts {
                    let offset = delay * part / parts;
                    self.render(time + offset, &mut grid);
                    clip.push(delay * (part + 1) / parts - offset, &grid)?;
                }
                time += delay;
            }
            return Ok(clip);
        }
        let frames = if animated {
            (duration * 30).div_ceil(1000)
        } else {
            1
        };
        for i in 0..frames {
            let time = i * duration / frames;
            self.render(time, &mut grid);
            clip.push((i + 1) * duration / frames - time, &grid)?;
        }
        Ok(clip)
    }
}

struct Canvas<'a> {
    grid: &'a mut [u32],
    p: Pose,
    tint: u32,
}
impl Canvas<'_> {
    fn stamp(&mut self, w: usize, h: usize, sample: impl Fn(usize, usize) -> u32) {
        if w * h == 0 {
            return;
        }
        let (dw, dh) = (
            (w as i32 * self.p.scale / 100).max(1),
            (h as i32 * self.p.scale / 100).max(1),
        );
        let (ox, oy) = (160 + self.p.x - dw / 2, 60 + self.p.y - dh / 2);
        for y in oy.max(0)..(oy + dh).min(120) {
            let sy = ((2 * (y - oy) + 1) as usize * h) / (2 * dh as usize);
            for x in ox.max(0)..(ox + dw).min(320) {
                let sx = ((2 * (x - ox) + 1) as usize * w) / (2 * dw as usize);
                self.put(x, y, sample(sx, sy));
            }
        }
    }
    fn put(&mut self, x: i32, y: i32, word: u32) {
        if word >> 24 <= 32 || !(0..320).contains(&x) || !(0..120).contains(&y) {
            return;
        }
        let dst = &mut self.grid[y as usize * WIDTH + x as usize];
        if self.tint == 0xffffff && self.p.opacity == 100 {
            *dst = word;
            return;
        }
        let alpha = self.p.opacity as u32;
        let channel = |s: u32| {
            let src = ((word >> s) & 255) * ((self.tint >> s) & 255) / 255;
            ((src * alpha + ((*dst >> s) & 255) * (100 - alpha)) / 100) << s
        };
        *dst = (word & 0xff000000) | channel(16) | channel(8) | channel(0);
    }
}

// Text uses large ASCII strokes, so it stays legible after the 16:9 preview is reduced.
fn letter(b: u8) -> [u8; 7] {
    match b.to_ascii_uppercase() {
        b'B' => [30, 17, 17, 30, 17, 17, 30],
        b'C' => [15, 16, 16, 16, 16, 16, 15],
        b'D' => [30, 17, 17, 17, 17, 17, 30],
        b'E' => [31, 16, 16, 30, 16, 16, 31],
        b'F' => [31, 16, 16, 30, 16, 16, 16],
        b'G' => [15, 16, 16, 23, 17, 17, 15],
        b'H' => [17, 17, 17, 31, 17, 17, 17],
        b'I' => [31, 4, 4, 4, 4, 4, 31],
        b'J' => [7, 2, 2, 2, 2, 18, 12],
        b'K' => [17, 18, 20, 24, 20, 18, 17],
        b'L' => [16, 16, 16, 16, 16, 16, 31],
        b'N' => [17, 25, 25, 21, 19, 19, 17],
        b'P' => [30, 17, 17, 30, 16, 16, 16],
        b'Q' => [14, 17, 17, 17, 21, 18, 13],
        b'R' => [30, 17, 17, 30, 20, 18, 17],
        b'S' => [15, 16, 16, 14, 1, 1, 30],
        b'T' => [31, 4, 4, 4, 4, 4, 4],
        b'U' => [17, 17, 17, 17, 17, 17, 14],
        b'V' => [17, 17, 17, 17, 17, 10, 4],
        b'Y' => [17, 17, 10, 4, 4, 4, 4],
        b'Z' => [31, 1, 2, 4, 8, 16, 31],
        b'2' => [14, 17, 1, 2, 4, 8, 31],
        b'3' => [30, 1, 1, 14, 1, 1, 30],
        b'4' => [2, 6, 10, 18, 31, 2, 2],
        b'5' => [31, 16, 16, 30, 1, 1, 30],
        b'6' => [14, 16, 16, 30, 17, 17, 14],
        b'7' => [31, 1, 2, 4, 8, 8, 8],
        b'9' => [14, 17, 17, 15, 1, 1, 14],
        ch => crate::font::FONT
            .iter()
            .find(|e| e.0 == ch)
            .map_or([0; 7], |e| e.1),
    }
}
