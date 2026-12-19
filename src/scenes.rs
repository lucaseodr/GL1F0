mod canvas;
mod dna;
mod equalizer;
mod matrix;
mod nebula;
mod ocean;
mod ronin;
mod sakura;
mod singularity;
mod six_seven;
mod terra;
mod tokyo;
mod void;
use crate::{
    Cell, Frame,
    clip::{Clip, Fit},
};

// The grid geometry is fixed for the lifetime of a Frame. Temporary column
// tables are rebuilt in their original buffers, even when time jumps.
#[derive(Default)]
pub(crate) struct Cache {
    active: Option<Scene>,
    void: Vec<void::Ray>,
    sakura: sakura::Garden,
    tokyo: Vec<tokyo::Tower>,
    nebula: Vec<nebula::Particle>,
    matrix: Vec<matrix::Stream>,
    terra: terra::Globe,
    singularity: Vec<singularity::Lens>,
    illustration: Vec<u32>,
    ronin: ronin::Layer,
    iris: Vec<Iris>,
    aurora: Vec<AuroraColumn>,
    rays: Vec<Ray>,
    pulses: Vec<f32>,
    hills: Vec<Hill>,
}

struct AuroraColumn {
    sway: f32,
    wave: f32,
    fade: f32,
    color: u32,
}

#[derive(Clone, Copy, Default)]
struct Ray {
    seed: u32,
    phase: f32,
    detail: f32,
}

struct Hill {
    peak: f32,
    ridge: f32,
    shore: f32,
    cut: f32,
    clouds: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    Orbit,
    Iris,
    Prism,
    Summit,
    Aurora,
    Singularity,
    Terra,
    Matrix,
    Nebula,
    Ocean,
    Tokyo,
    Sakura,
    Dna,
    Void,
    Equalizer,
    SixSeven,
    Ronin,
}
pub const SCENES: [Scene; 17] = [
    Scene::Orbit,
    Scene::Iris,
    Scene::Prism,
    Scene::Summit,
    Scene::Aurora,
    Scene::Singularity,
    Scene::Terra,
    Scene::Matrix,
    Scene::Nebula,
    Scene::Ocean,
    Scene::Tokyo,
    Scene::Sakura,
    Scene::Dna,
    Scene::Void,
    Scene::Equalizer,
    Scene::SixSeven,
    Scene::Ronin,
];

impl Scene {
    /// Optional local editions. Keep the same scene ID in the library,
    /// playlists and profiles, and share one clip between all monitors.
    pub fn local_clip(self) -> Option<&'static Clip> {
        use std::sync::OnceLock;
        static SIX_SEVEN: OnceLock<Option<Clip>> = OnceLock::new();
        static RONIN: OnceLock<Option<Clip>> = OnceLock::new();
        let slot = match self {
            Self::SixSeven => &SIX_SEVEN,
            Self::Ronin => &RONIN,
            _ => return None,
        };
        slot.get_or_init(|| {
            let dir = std::env::current_exe().ok()?.with_file_name("Scenes");
            Clip::load(&dir.join(format!("{}.glifo", self.name()))).ok()
        })
        .as_ref()
    }

    pub fn display_name(self) -> &'static str {
        use crate::i18n::t;
        match self {
            Self::Orbit => t::scene_orbit(),
            Self::Iris => t::scene_iris(),
            Self::Prism => t::scene_prism(),
            Self::Terra => t::scene_terra(),
            Self::Singularity => t::scene_singularity(),
            Self::Nebula => t::scene_nebula(),
            Self::Ocean => t::scene_ocean(),
            Self::Void => t::scene_void(),
            Self::Equalizer => t::scene_equalizer(),
            Self::Dna => t::scene_dna(),
            Self::Tokyo => t::scene_tokyo(),
            _ => self.name(),
        }
    }

    /// Stable name for playlist storage and optional local clip paths.
    pub fn name(self) -> &'static str {
        match self {
            Self::Singularity => "Singularity",
            Self::Terra => "Terra",
            Self::Matrix => "Matrix",
            Self::Nebula => "Nebula",
            Self::Ocean => "Ocean",
            Self::Tokyo => "Tokyo",
            Self::Sakura => "Sakura",
            Self::Dna => "DNA",
            Self::Void => "Void",
            Self::Equalizer => "Equalizer",
            Self::SixSeven => "Six Seven",
            Self::Ronin => "Ronin",
            Self::Orbit => "Órbita",
            Self::Iris => "Íris",
            Self::Prism => "Prisma",
            Self::Summit => "Fuji",
            Self::Aurora => "Aurora",
        }
    }

    /// A still backdrop with animated foreground must keep the scene clock running.
    pub fn playback_clip(self) -> Option<&'static Clip> {
        match self {
            Self::Ronin => None,
            _ => self.local_clip(),
        }
    }

    pub fn thumbnail(self) -> Frame {
        self.poster(432, 243)
    }
    pub fn poster(self, width: usize, height: usize) -> Frame {
        let mut frame = Frame::new(width, height, 3);
        if let Some(clip) = self.local_clip() {
            let cover = match self {
                Self::Ronin => ronin::pose(clip),
                _ => clip.count().saturating_sub(2),
            };
            clip.render(&mut frame, cover.min(clip.count() - 1));
        } else {
            self.render(&mut frame, 2.);
        }
        frame.scene_cache = Cache::default();
        frame
    }

    pub fn render(self, frame: &mut Frame, time: f32) {
        self.render_with_audio(frame, time, None)
    }

    pub fn render_with_audio(self, frame: &mut Frame, time: f32, levels: Option<&[f32; 32]>) {
        self.render_fit(frame, time, levels, Fit::Contain)
    }

    pub fn render_fit(self, frame: &mut Frame, time: f32, levels: Option<&[f32; 32]>, fit: Fit) {
        let mut cache = std::mem::take(&mut frame.scene_cache);
        if cache.active != Some(self) {
            cache = Cache {
                active: Some(self),
                ..Default::default()
            };
        }
        match self {
            Self::Ronin => ronin::render(frame, time, fit, &mut cache.ronin),
            Self::SixSeven => match self.local_clip() {
                Some(clip) => clip.render_fit(frame, clip.index((time * 1000.) as u64), fit),
                None => six_seven::render(frame, time, &mut cache.illustration),
            },
            Self::Singularity => singularity::render(frame, time, &mut cache.singularity),
            Self::Terra => terra::render(frame, time, &mut cache.terra),
            Self::Matrix => matrix::render(frame, time, &mut cache.matrix),
            Self::Nebula => nebula::render(frame, time, &mut cache.nebula),
            Self::Ocean => ocean::render(frame, time),
            Self::Tokyo => tokyo::render(frame, time, &mut cache.tokyo),
            Self::Sakura => sakura::render(frame, time, &mut cache.sakura),
            Self::Dna => dna::render(frame, time),
            Self::Void => void::render(frame, time, &mut cache.void),
            Self::Equalizer => match levels {
                Some(levels) => equalizer::spectrum(frame, time, levels),
                None => equalizer::render(frame, time),
            },
            Self::Orbit => frame.draw(|x, y, i| orbit(x, y, time, hash(i))),
            Self::Iris => {
                let pupil = 0.175 + 0.018 * (time * 1.7).sin();
                // Only the pupil radius, filament phase and halo change with time.
                if cache.iris.is_empty() {
                    frame.draw(|x, y, i| {
                        let cell = Iris::new(x, y, hash(i));
                        let color = cell.sample(time, pupil);
                        cache.iris.push(cell);
                        color
                    });
                } else {
                    frame.draw(|_, _, i| cache.iris[i as usize].sample(time, pupil))
                }
            }
            Self::Prism => {
                cache.pulses.clear();
                cache.pulses.extend(
                    frame
                        .columns()
                        .map(|x| 0.84 + 0.16 * (time * 2.3 - x * 5.).sin()),
                );
                frame.draw_indexed(|x, y, i, col| prism(x, y, time, hash(i), cache.pulses[col]))
            }
            Self::Summit => {
                cache.hills.clear();
                cache.hills.extend(frame.columns().map(|x| {
                    let peak = (x + 0.25).abs();
                    Hill {
                        peak,
                        ridge: -0.59 + 0.74 * peak.min(1.1) + 0.018 * (x * 23.).sin(),
                        shore: 0.19 + 0.045 * (x * 7.).cos() + 0.023 * (x * 21.).sin(),
                        cut: (x * 67.).sin() * 0.07,
                        clouds: (x * 3. + time * 0.23).sin(),
                    }
                }));
                frame.draw_indexed(|x, y, i, col| summit(x, y, time, hash(i), &cache.hills[col]))
            }
            Self::Aurora => {
                cache.aurora.clear();
                cache.aurora.extend(frame.columns().map(|x| {
                    let phase = x * 3. + time * 0.43;
                    AuroraColumn {
                        sway: 0.24 * phase.sin(),
                        wave: 0.13 * (phase * 2.1 - time * 0.7).sin(),
                        fade: unit(1.45 - x.abs() * 0.83),
                        color: mix(0x33edff, 0xbf42ff, 0.5 + 0.55 * (phase * 0.76).sin()),
                    }
                }));
                let init = cache.rays.len() != frame.cell_count();
                if init {
                    cache.rays.resize(frame.cell_count(), Ray::default());
                }
                frame.draw_indexed(|x, y, i, col| {
                    let ray = &mut cache.rays[i as usize];
                    if init {
                        *ray = Ray {
                            seed: hash(i),
                            phase: x * 51. + y * 12.,
                            detail: (x * 129. + y * 31.).sin() * 0.09,
                        };
                    }
                    aurora(y, time, &cache.aurora[col], ray)
                })
            }
        }
        frame.scene_cache = cache;
    }
}

fn hash(mut n: u32) -> u32 {
    n = n.wrapping_add(0x9e3779b9);
    n = (n ^ (n >> 16)).wrapping_mul(0x7feb352d);
    n = (n ^ (n >> 15)).wrapping_mul(0x846ca68b);
    n ^ (n >> 16)
}

fn noise(seed: u32) -> f32 {
    (seed & 65535) as f32 / 65535.
}
fn unit(a: f32) -> f32 {
    a.clamp(0., 1.)
}
fn mix(a: u32, b: u32, t: f32) -> u32 {
    let t = (unit(t) * 256.) as u32;
    let rb = ((a & 0xff00ff) * (256 - t) + (b & 0xff00ff) * t) >> 8;
    let g = ((a & 0xff00) * (256 - t) + (b & 0xff00) * t) >> 8;
    (rb & 0xff00ff) | (g & 0xff00)
}
fn ink(color: u32, light: f32, seed: u32) -> Cell {
    const RAMP: &[u8] = b"..::-+x=o*OXA0%8#MW@";
    let value = light * (0.84 + 0.32 * noise(seed));
    if value < 0.055 {
        return Cell::default();
    }
    let i = (unit(value) * 16.) as usize + (seed >> 30) as usize;
    let rgb = mix(0x060912, color, value * 1.28 + 0.16);
    Cell::new(RAMP[i], rgb)
}

fn sky(t: f32, seed: u32) -> Cell {
    if seed >> 24 > 3 {
        return Cell::default();
    }
    let n = noise(seed);
    let brightness = (0.76 + 0.24 * (t * 1.6 + n * 74.).sin()) * (0.28 + n * 0.72);
    let glyph = match seed % 57 {
        0 => b'*',
        1..=5 => b'+',
        6..=10 => b':',
        _ => b'.',
    };
    Cell::new(glyph, mix(0x0e1941, 0xc3eeff, brightness))
}

fn orbit(x: f32, y: f32, t: f32, s: u32) -> Cell {
    let u = 0.977 * x - 0.213 * y;
    let v = 0.213 * x + 0.977 * y;
    let d = u * u + v * v;
    let ring = u * u + v * v * 21.;
    let radius = 0.64;
    let inside = d < radius * radius;
    if (0.61..2.08).contains(&ring) && (!inside || v > 0.) {
        let r = ring.sqrt();
        let stripe = (r * 155.).sin() * 0.15 + (r * 61.).sin() * 0.10;
        let band = if (1.19..1.24).contains(&r) || (0.9..0.92).contains(&r) {
            0.08
        } else if r < 1.19 {
            0.88
        } else {
            0.50
        };
        let light = (band + stripe) * (0.82 + 0.18 * (u * 9. + t).cos());
        return ink(
            mix(0xff9960, 0xfff2cd, (r * 27.).cos() * 0.5 + 0.5),
            light,
            s,
        );
    }
    if inside {
        let z = (radius * radius - d).sqrt();
        let lon = u.atan2(z) + t * 0.23;
        let a = v + 0.023 * (lon * 4. + v * 12.).sin() + 0.009 * (lon * 8. - v * 41.).sin();
        let wave = 0.52 + 0.30 * (a * 34.).sin() + 0.14 * (a * 106. + lon * 3.).cos();
        let ocean = mix(0x3771d1, 0x87efff, wave);
        let cloud = mix(0xe86032, 0xffefb0, wave);
        let col = mix(ocean, cloud, unit((0.47 - a.abs()) * 9.0));
        let rim = (1. - z / radius).powi(3);
        let light = unit((z * 0.9 - u * 0.86 - v * 0.75) * 1.45 + 0.25);
        return ink(
            mix(col, 0xb2eeff, rim),
            light * (0.62 + wave * 0.56) + rim * 0.60,
            s,
        );
    }
    let moon = (x + 1.07).powi(2) + (y - 0.57).powi(2);
    if moon < 0.0064 {
        return ink(0xd6eafa, 0.72 - (x + 1.07) * 5. - (y - 0.57) * 6., s);
    }
    if d < 0.58 {
        return ink(0x468bf6, (0.58 - d) * 2.8, s);
    }
    sky(t, s)
}

enum Iris {
    Still(Cell),
    Halo {
        seed: u32,
        base: f32,
        phase: f32,
        fade: f32,
    },
    Fiber {
        seed: u32,
        r: f32,
        angle: f32,
        detail: f32,
        spiral: f32,
        color: u32,
        ring: f32,
    },
}

impl Iris {
    const RED: u32 = 0xff3020;

    fn new(x: f32, y: f32, seed: u32) -> Self {
        let lid = 0.58 - 0.35 * x * x - y.abs();
        if lid < -0.34 {
            return Self::Still(Cell::default());
        }
        if lid < 0. {
            return Self::Halo {
                seed,
                base: 0.7 / (1. + lid * lid * 130.),
                phase: x * 35. + y * 8.,
                fade: unit(1. + lid * 3.),
            };
        }
        let r = (x * x + y * y).sqrt();
        if r > 0.57 {
            return Self::Still(ink(0xff9070, 0.24 + 0.68 * unit(1. - lid * 5.), seed));
        }
        let a = y.atan2(x);
        Self::Fiber {
            seed,
            r,
            angle: a * 51. + r * 14.,
            detail: 0.12 * (a * 103. - r * 18.).sin(),
            spiral: a * 6. - r * 35.,
            color: mix(Self::RED, 0xffcf76, unit((0.34 - r) * 6.)),
            ring: if (0.44..0.47).contains(&r) {
                0.12
            } else {
                0.85
            },
        }
    }

    fn sample(&self, t: f32, pupil: f32) -> Cell {
        match *self {
            Self::Still(cell) => cell,
            Self::Halo {
                seed,
                base,
                phase,
                fade,
            } => ink(Self::RED, base + 0.15 * (phase + t).cos() * fade, seed),
            Self::Fiber {
                seed,
                r,
                angle,
                detail,
                spiral,
                color,
                ring,
            } => {
                if r < pupil {
                    return ink(Self::RED, unit((r - pupil + 0.02) * 46.), seed);
                }
                let filaments = 0.18 * (angle + t).cos() + detail;
                ink(
                    color,
                    ring + filaments + (spiral + t * 1.5).sin() * 0.22,
                    seed,
                )
            }
        }
    }
}

fn prism(x: f32, y: f32, t: f32, s: u32, pulse: f32) -> Cell {
    let edge = ((x.abs() * 1.72 - y - 0.64) * 0.5).max(y - 0.50);
    let glow = 1. / (1. + edge * edge * 780.);
    if x > 0.23 && edge > 0. {
        let v = (y + 0.12) / (0.045 + 0.25 * x) + 0.5;
        if (0.0..1.).contains(&v) {
            let colors = [
                0xff4141, 0xff8d1c, 0xffed5c, 0x59ff87, 0x31e5ff, 0x408aff, 0xb465ff,
            ];
            return ink(colors[(v * 7.) as usize], pulse + glow, s);
        }
    }
    let beam = (y + 0.12 + 0.20 * (x + 0.30)).abs();
    let incoming = if x < -0.29 {
        1. / (1. + beam * beam * 4200.)
    } else {
        0.
    };
    let center = if edge < 0. {
        0.11 + 0.43 / (1. + (y + 0.12).powi(2) * 500.)
    } else {
        0.
    };
    let light = 1.22 * glow + incoming + center;
    if light < 0.07 {
        sky(t, s)
    } else {
        ink(mix(0x599af9, 0xffffff, light), light * pulse, s)
    }
}

fn summit(x: f32, y: f32, t: f32, s: u32, hill: &Hill) -> Cell {
    let water = y > 0.265;
    let h = if water {
        let ripple = (y * 180. + t * 2.5 + x * 3.).sin() * 0.024 + (noise(s) - 0.5) * 0.051;
        0.53 - y + ripple
    } else {
        y
    };
    let sun = (x - 0.66).powi(2) + (h + 0.31).powi(2);
    let (color, mut light) = if h > hill.shore {
        (0x7255ab, 0.40)
    } else if h > hill.ridge {
        let cut = (x * 37. / (h + 0.87)).sin() * 0.07 + hill.cut;
        if h < -0.34 + cut {
            (0xffebdf, 0.94 - hill.peak * 0.5)
        } else {
            (
                mix(0x4445ad, 0xf78cad, unit((x + 0.25) * 1.7)),
                0.58 + cut * 2. - h * 0.29,
            )
        }
    } else if sun < 0.081 {
        (0xfff7ae, 1.15)
    } else {
        let band = (h * 59. + hill.clouds).sin();
        (
            mix(0x5938ae, 0xff9255, h + 0.98),
            0.67 + 0.13 * band + h * 0.31,
        )
    };
    if water {
        light *= 0.62 + 0.31 * (y * 250. + t * 3. + x * 2.).cos() + 0.20 * noise(s);
    }
    ink(color, light, s)
}

fn aurora(y: f32, t: f32, col: &AuroraColumn, data: &Ray) -> Cell {
    let s = data.seed;
    let h = y + 0.10 - col.sway - col.wave;
    let fold = 1. / (1. + h * h * 11.);
    // Even the brightest ray is below the sky cutoff in this region.
    if fold * col.fade * 1.20 < 0.12 {
        return sky(t, s);
    }
    let ray = (data.phase + t).cos() * 0.19 + data.detail;
    let light = fold * (0.91 + ray) * col.fade;
    if light < 0.12 {
        return sky(t, s);
    }
    ink(mix(col.color, 0x7dffb0, unit(h * 3.)), light, s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::BLACK;
    #[test]
    fn scenes_are_visible_deterministic_and_animated() {
        for scene in SCENES {
            let mut frame = Frame::new(640, 360, 4);
            scene.render(&mut frame, 0.);
            let first = frame.pixels.clone();
            assert!(first.iter().filter(|&&p| p != BLACK).count() > 2000);
            scene.render(&mut frame, 1.);
            assert_ne!(first, frame.pixels);
            scene.render(&mut frame, 0.);
            assert_eq!(first, frame.pixels);
        }
    }
}
