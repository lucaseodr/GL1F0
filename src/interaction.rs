//! Interactive layers operate on packed ASCII cells, before either rasterizer.
use crate::{Cell, Frame, painter::Painter, playlist::Transition, settings::Settings};

mod hud;

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Readings {
    pub hour: u8,
    pub minute: u8,
    pub cpu: Option<u8>,
    pub ram: Option<u8>,
    pub gpu: Option<u8>,
}

pub type Point = (f32, f32);
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub struct Input {
    pub readings: Readings,
    pub cursor: Option<Point>,
    pub click: Option<Point>,
    pub spectrum: Option<[f32; 32]>,
    pub elapsed: f32,
}

#[derive(Clone, Copy)]
struct Wave {
    origin: Point,
    age: f32,
}

#[derive(Default)]
pub struct Reactor {
    drift: f32,
    offset: Point,
    waves: [Option<Wave>; 3],
    scratch: Option<Frame>,
    transition: Option<Blend>,
}

struct Blend {
    style: Transition,
    old: Vec<u32>,
    age: f32,
}
impl Blend {
    fn mix(&mut self, cells: &mut [u32], cols: usize, dt: f32) -> bool {
        self.age += dt;
        if self.age >= 0.6 || cells.len() != self.old.len() {
            return false;
        }
        let progress = self.age / 0.6;
        let edge = (progress * cols as f32) as usize;
        let threshold = (progress * u32::MAX as f32) as u32;
        for (i, (dst, &src)) in cells.iter_mut().zip(&self.old).enumerate() {
            let keep = match self.style {
                Transition::Dissolve => {
                    let v = (i as u32).wrapping_mul(0x9e3779b9);
                    (v ^ (v >> 16)).wrapping_mul(0x85ebca6b) >= threshold
                }
                Transition::Wipe => i % cols >= edge,
                Transition::Cut => false,
            };
            if keep {
                *dst = src;
            }
        }
        true
    }
}

impl Reactor {
    pub fn transition(&mut self, frame: &Frame, style: Transition) {
        // Keep one packed word per outgoing cell, never a second player or raster.
        self.transition = (style != Transition::Cut).then(|| Blend {
            style,
            age: 0.,
            old: frame.grid.clone().unwrap_or_else(|| {
                frame
                    .previous
                    .iter()
                    .map(|c| (u32::from(c.glyph) << 24) | (c.rgb & 0xffffff))
                    .collect()
            }),
        });
    }
    pub fn transitioning(&self) -> bool {
        self.transition.is_some()
    }

    /// Keep static clips asleep once the last wave and camera motion settle.
    pub fn settled(&self, cursor: Option<Point>) -> bool {
        let (x, y) = cursor.unwrap_or((0.5, 0.5));
        self.waves[0].is_none()
            && (x - 0.5 - self.offset.0).abs() < 0.0005
            && (y - 0.5 - self.offset.1).abs() < 0.0005
    }
    pub fn draw(
        &mut self,
        painter: &mut Painter,
        frame: &mut Frame,
        cfg: Settings,
        input: Input,
        render: impl FnOnce(&mut Frame),
    ) {
        let opt = cfg.interaction;
        if !self.transitioning()
            && !opt.particles
            && !opt.pointer()
            && !opt.indicators()
            && input.spectrum.is_none()
        {
            if self.scratch.is_some() || self.offset != (0., 0.) || self.waves[0].is_some() {
                *self = Self::default();
            }
            painter.draw(frame, cfg.visual, render);
            return;
        }
        let dt = input.elapsed.max(0.);
        if opt.ripple {
            for item in &mut self.waves {
                if let Some(w) = item {
                    w.age += dt;
                    if w.age >= 1. {
                        *item = None;
                    }
                }
            }
            if let Some(origin) = input.click {
                self.waves.rotate_right(1);
                self.waves[0] = Some(Wave { origin, age: 0. });
            }
        } else {
            self.waves = [None; 3];
        }
        if opt.parallax {
            let (x, y) = input.cursor.unwrap_or((0.5, 0.5));
            let blend = 1. - (-dt * 10.).exp();
            self.offset.0 += (x - 0.5 - self.offset.0) * blend;
            self.offset.1 += (y - 0.5 - self.offset.1) * blend;
        } else {
            self.offset = (0., 0.)
        }
        // GPU frames are already packed. Only the GDI path needs a staging grid.
        let native = frame.grid.is_none();
        let target = if native {
            frame.set_surface(cfg.visual.background.0, cfg.visual.glow as u32);
            if self.scratch.as_ref().is_none_or(|f| {
                (f.width, f.height, f.pitch()) != (frame.width, frame.height, frame.pitch())
            }) {
                self.scratch = Some(Frame::for_grid(frame.width, frame.height, frame.pitch()));
            }
            self.scratch.as_mut().unwrap()
        } else {
            &mut *frame
        };
        painter.draw(target, cfg.visual, render);
        let cols = target.width / target.font.w;
        let rows = target.height / target.font.h;
        let aspect = target.font.h as f32 / target.font.w as f32;
        let cells = target.grid.as_mut().unwrap();
        if !cells.is_empty() {
            let mut layer = Layer {
                cells,
                cols,
                rows,
                aspect,
            };
            if opt.particles {
                self.drift += dt.min(0.12) * crate::settings::SPEED[cfg.speed];
                layer.travel(self.drift);
            }
            if opt.parallax {
                layer.shift(self.offset)
            }
            if let Some(bands) = input.spectrum.as_ref() {
                layer.pulse(bands)
            }
            if opt.light
                && let Some(point) = input.cursor
            {
                layer.ring(point, 0., 0.12, 0.8)
            }
            for w in self.waves.iter().flatten() {
                layer.ring(w.origin, 0.015 + w.age * 0.51, 0.039, 1. - w.age);
            }
            if opt.indicators() {
                layer.hud(opt, input.readings)
            }
        }
        if let Some(blend) = &mut self.transition
            && !blend.mix(cells, cols, dt)
        {
            self.transition = None;
        }
        if native {
            let pixels = self.scratch.as_ref().unwrap().grid.as_ref().unwrap();
            frame.draw(|_, _, i| {
                let v = pixels[i as usize];
                Cell::new((v >> 24) as u8, v & 0xffffff)
            });
            if !self.transitioning()
                && !opt.particles
                && !opt.pointer()
                && !opt.indicators()
                && input.spectrum.is_none()
            {
                self.scratch = None;
            }
        }
    }
}

struct Layer<'a> {
    cells: &'a mut [u32],
    cols: usize,
    rows: usize,
    aspect: f32,
}

fn brighten(cell: &mut u32, power: f32) {
    if *cell >> 24 <= 32 {
        return;
    }
    let lift = (power * 145.) as u32;
    let channel = |shift: u32| (((*cell >> shift) & 255) + lift).min(255) << shift;
    *cell = (*cell & 0xff000000) | channel(16) | channel(8) | channel(0);
}

impl Layer<'_> {
    // A particle has one trajectory across the virtual desktop. Draw a short
    // tail in cell coordinates along the long axis, before splitting the frame.
    fn travel(&mut self, time: f32) {
        let horizontal = self.cols as f32 >= self.rows as f32 * self.aspect;
        let (along, across) = if horizontal {
            (self.cols, self.rows)
        } else {
            (self.rows, self.cols)
        };
        for n in 0..(self.cells.len() / 720).clamp(12, 800) {
            let seed = (n as u32).wrapping_mul(0x9e3779b9);
            let speed = 0.035 + 0.085 * ((seed >> 8) & 255) as f32 / 255.;
            let phase = (seed >> 16) as f32 / 65536.;
            let pos = ((phase + time * speed).fract() * along as f32) as usize;
            let lane = (seed & 65535) as f32 / 65536.;
            let wave = (time * 0.67 + phase * 32.).sin() * 0.035;
            let track = ((lane + wave).rem_euclid(1.) * across as f32) as usize % across;
            let warm = seed & 1 == 0;
            let trail = if warm {
                [0x2bffe3ab, 0x3affa468, 0x2e985131]
            } else {
                [0x2ac7faff, 0x3a66ceee, 0x2e336597]
            };
            for (k, value) in trail.into_iter().enumerate() {
                let p = (pos + along - k % along) % along;
                let i = if horizontal {
                    track * self.cols + p
                } else {
                    p * self.cols + track
                };
                self.cells[i] = value;
            }
        }
    }
    fn shift(&mut self, (x, y): Point) {
        let short = self.cols.min((self.rows as f32 * self.aspect) as usize) as f32;
        let dx = (-x * short * 0.067).round() as isize;
        let dy = (-y * short * 0.067 / self.aspect).round() as isize;
        let (w, h) = (self.cols, self.rows);
        if dx != 0 || dy != 0 {
            let count = (h - dy.unsigned_abs()) * w;
            let from = (-dy).max(0) as usize * w;
            let dest = dy.max(0) as usize * w;
            self.cells.copy_within(from..from + count, dest);
            self.cells[..dest].fill(0);
            self.cells[dest + count..].fill(0);
            if dx != 0 {
                for row in self.cells.chunks_exact_mut(w) {
                    let offset = dx.unsigned_abs();
                    if dx > 0 {
                        row.copy_within(..w - offset, offset);
                        row[..offset].fill(0)
                    } else {
                        row.copy_within(offset.., 0);
                        row[w - offset..].fill(0)
                    }
                }
            }
        }
        // A sparse foreground of nearer motes moves twice as far as the scene.
        for n in 0..(w * h / 300).max(12) {
            let seed = (n as u32).wrapping_mul(0x9e3779b9);
            let col = ((seed >> 16) as isize + dx * 2).rem_euclid(w as isize) as usize;
            let row = ((seed & 65535) as isize + dy * 2).rem_euclid(h as isize) as usize;
            let cell = &mut self.cells[row * w + col];
            if *cell >> 24 <= 32 {
                *cell = if seed % 7 == 1 {
                    0x2baedcff
                } else {
                    0x2e577aa3
                }
            }
        }
    }

    fn pulse(&mut self, bands: &[f32; 32]) {
        // Bass, mids and treble form mirrored bands radiating from the centre.
        for (i, &power) in bands.iter().enumerate() {
            if power < 0.01 {
                continue;
            }
            let start = i * self.cols / 64;
            let end = (i + 1) * self.cols / 64;
            for row in self.cells.chunks_exact_mut(self.cols) {
                for j in start..end {
                    brighten(&mut row[self.cols / 2 + j], power);
                    brighten(&mut row[self.cols / 2 - 1 - j], power);
                }
            }
        }
    }

    fn ring(&mut self, (x, y): Point, radius: f32, width: f32, strength: f32) {
        let scale = (self.cols as f32).min(self.rows as f32 * self.aspect);
        let (cx, cy) = (x * self.cols as f32, y * self.rows as f32);
        let r = radius * scale;
        let width = (width * scale).max(1.4);
        let outer = r + width;
        let inner = (r - width).max(0.);
        let top = (cy - outer / self.aspect).floor() as usize;
        let bottom = ((cy + outer / self.aspect).ceil() as usize).min(self.rows);
        for j in top..bottom {
            let dy = (j as f32 + 0.5 - cy) * self.aspect;
            let span = (outer * outer - dy * dy).max(0.).sqrt();
            let left = (cx - span).floor() as usize;
            let right = ((cx + span).ceil() as usize).min(self.cols);
            for i in left..right {
                let d2 = (i as f32 + 0.5 - cx).powi(2) + dy * dy;
                if d2 < inner * inner {
                    continue;
                }
                let light = (1. - (d2.sqrt() - r).abs() / width) * strength;
                if light <= 0. {
                    continue;
                }
                let cell = &mut self.cells[j * self.cols + i];
                if *cell >> 24 > 32 {
                    brighten(cell, light)
                } else if light > 0.09 {
                    let glyph = if light > 0.65 {
                        b'+'
                    } else if light > 0.36 {
                        b':'
                    } else {
                        b'.'
                    };
                    *cell = (u32::from(glyph) << 24)
                        | ((light * 111.) as u32) << 16
                        | ((light * 216.) as u32) << 8
                        | (light * 255.) as u32;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{scenes::Scene, settings::Interaction};
    #[test]
    fn overlay_matches_gpu_grid_at_each_corner_and_clears_after_reset() {
        use crate::settings::Corner::*;
        for corner in [TopLeft, TopRight, BottomLeft, BottomRight] {
            let cfg = Settings {
                interaction: Interaction {
                    clock: true,
                    cpu: true,
                    ram: true,
                    gpu: true,
                    corner,
                    particles: true,
                    light: true,
                    ripple: true,
                    parallax: true,
                },
                ..Default::default()
            };
            let input = Input {
                readings: Readings {
                    hour: 23,
                    minute: 59,
                    cpu: Some(8),
                    ram: Some(100),
                    gpu: None,
                },
                cursor: Some((0., 0.)),
                click: Some((0.999, 0.999)),
                elapsed: 0.2,
                spectrum: Some([0.4; 32]),
            };
            let mut raster = Frame::new(641, 363, 6);
            let mut grid = Frame::for_grid(641, 363, 6);
            let scene = |f: &mut Frame| Scene::Terra.render(f, 2.);
            for frame in [&mut raster, &mut grid] {
                Reactor::default().draw(&mut Painter::default(), frame, cfg, input, scene);
            }
            let mut reference = Frame::new(641, 363, 6);
            reference.draw(|_, _, i| {
                let a = grid.grid.as_ref().unwrap()[i as usize];
                Cell::new((a >> 24) as u8, a & 0xffffff)
            });
            assert_eq!(reference.pixels(), raster.pixels());
            assert!(grid.grid.unwrap().contains(&0x23ff965f));
            scene(&mut reference);
            Reactor::default().draw(
                &mut Painter::default(),
                &mut raster,
                Settings::default(),
                Input::default(),
                scene,
            );
            assert_eq!(reference.pixels(), raster.pixels());
        }
    }
    #[test]
    fn effects_are_scoped_bounded_and_neutral_after_reset() {
        let mut f = Frame::for_grid(480, 270, 6);
        let mut p = Painter::default();
        let mut r = Reactor::default();
        let mut cfg = Settings::default();
        let base = |f: &mut Frame| Scene::Orbit.render(f, 1.);
        base(&mut f);
        let original = f.grid.clone();
        for interaction in [
            Interaction {
                light: true,
                ..Default::default()
            },
            Interaction {
                ripple: true,
                ..Default::default()
            },
            Interaction {
                parallax: true,
                ..Default::default()
            },
            Interaction::default(),
        ] {
            cfg.interaction = interaction;
            for _ in 0..5 {
                r.draw(
                    &mut p,
                    &mut f,
                    cfg,
                    Input {
                        readings: Readings::default(),
                        cursor: Some((0.75, 0.7)),
                        click: Some((0.12, 0.23)),
                        elapsed: 0.1,
                        spectrum: (!interaction.pointer()).then_some([0.85; 32]),
                    },
                    base,
                );
            }
            assert_ne!(original, f.grid);
            r.draw(&mut p, &mut f, Settings::default(), Input::default(), base);
            assert_eq!(original, f.grid);
            assert!(r.waves.iter().all(Option::is_none));
        }
    }
}

#[test]
fn transitions_mix_identical_cells_on_gpu_and_gdi_then_release_buffers() {
    for style in [Transition::Dissolve, Transition::Wipe, Transition::Cut] {
        let mut grid = Frame::for_grid(192, 108, 6);
        let mut raster = Frame::new(192, 108, 6);
        let mut a = Reactor::default();
        let mut b = Reactor::default();
        let mut painter = Painter::default();
        for (fx, frame) in [(&mut a, &mut grid), (&mut b, &mut raster)] {
            frame.draw(|_, _, _| Cell::new(b'A', 0xff0000));
            fx.transition(frame, style);
        }
        for dt in [0.3, 0.31] {
            for (fx, frame) in [(&mut a, &mut grid), (&mut b, &mut raster)] {
                fx.draw(
                    &mut painter,
                    frame,
                    Settings::default(),
                    Input {
                        elapsed: dt,
                        ..Default::default()
                    },
                    |f| f.draw(|_, _, _| Cell::new(b'B', 0xff)),
                );
            }
            let cells = grid.grid.as_ref().unwrap();
            let mixed = dt == 0.3 && style != Transition::Cut;
            assert_eq!(a.transitioning(), mixed);
            assert_eq!(cells.iter().any(|c| c >> 24 == 65), mixed);
            assert!(cells.iter().any(|c| c >> 24 == 66));
            for (&word, c) in cells.iter().zip(&raster.previous) {
                assert_eq!(*c, Cell::new((word >> 24) as u8, word & 0xffffff));
            }
        }
        assert!(b.scratch.is_none());
    }
}
#[test]
fn particles_cross_horizontal_and_vertical_seams_without_restarting() {
    for (cols, rows, step) in [(200, 50, 1), (50, 200, 50)] {
        let mut cells = vec![0; cols * rows];
        let mut layer = Layer {
            cells: &mut cells,
            cols,
            rows,
            aspect: 1.5,
        };
        let mut crossed = false;
        for t in 0..240 {
            layer.cells.fill(0);
            layer.travel(t as f32 / 24.);
            if (0..50).any(|lane| {
                let i = if step == 1 {
                    lane * cols + 100
                } else {
                    100 * cols + lane
                };
                matches!(layer.cells[i] >> 24, 42 | 43) && layer.cells[i - step] >> 24 == 58
            }) {
                crossed = true;
                break;
            }
        }
        assert!(crossed);
    }
}
