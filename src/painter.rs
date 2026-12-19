//! Transform packed cells once, before either output path expands the glyphs.
use crate::{
    Cell, Frame,
    visual::{Color, Visual},
};

#[derive(Default)]
pub struct Painter(Option<Box<Cache>>);

struct Cache {
    source: Frame,
    map: Vec<u32>,
    palette: [u32; 256],
    channels: [u8; 256],
    glyphs: [u8; 256],
    style: Option<Visual>,
}

impl Painter {
    pub fn draw(&mut self, frame: &mut Frame, style: Visual, render: impl FnOnce(&mut Frame)) {
        frame.set_surface(style.background.0, style.glow as u32);
        let filters = Visual {
            background: Color(crate::BLACK),
            glow: 0,
            ..style
        };
        if filters == Visual::default() {
            self.0 = None;
            render(frame);
            return;
        }
        let shape = |f: &Frame| (f.width, f.height, f.pitch());
        if self
            .0
            .as_ref()
            .is_none_or(|c| shape(&c.source) != shape(frame))
        {
            self.0 = Some(Box::new(Cache {
                source: Frame::for_grid(frame.width, frame.height, frame.pitch()),
                map: vec![],
                palette: [0; 256],
                channels: [0; 256],
                glyphs: [0; 256],
                style: None,
            }));
        }
        let cache = self.0.as_mut().unwrap();
        if cache.style != Some(filters) {
            cache.prepare(filters)
        }
        render(&mut cache.source);
        let input = cache.source.grid.as_ref().unwrap();
        let mapped = !cache.map.is_empty();
        let palette = style.palette.is_some();
        let ramp = style.glyphs != Default::default();
        let sample = |i: usize| {
            let src = if mapped { cache.map[i] as usize } else { i };
            if src >= input.len() {
                return 0;
            }
            let word = input[src];
            if word >> 24 <= 32 {
                return 0;
            }
            let (r, g, b) = (
                ((word >> 16) & 255) as usize,
                ((word >> 8) & 255) as usize,
                (word & 255) as usize,
            );
            let value = r.max(g).max(b);
            let glyph = if ramp {
                (cache.glyphs[value] as u32) << 24
            } else {
                word & 0xff000000
            };
            let rgb = if palette {
                cache.palette[value]
            } else if style.brightness != 100 {
                let ch = &cache.channels;
                ((ch[r] as u32) << 16) | ((ch[g] as u32) << 8) | ch[b] as u32
            } else {
                word & 0xffffff
            };
            glyph | rgb
        };
        if let Some(grid) = &mut frame.grid {
            for (i, out) in grid.iter_mut().enumerate() {
                *out = sample(i)
            }
        } else {
            frame.draw(|_, _, i| {
                let word = sample(i as usize);
                Cell::new((word >> 24) as u8, word & 0xffffff)
            })
        }
    }
}

impl Cache {
    fn prepare(&mut self, v: Visual) {
        let geometry = |v: Visual| (v.x, v.y, v.zoom, v.rotation, v.density);
        if self.style.map(geometry) != Some(geometry(v)) {
            self.map.clear();
            if geometry(v) != geometry(Visual::default()) {
                self.map.reserve(self.source.cell_count());
                let (w, h) = (self.source.font.w, self.source.font.h);
                let (cols, rows) = (self.source.width / w, self.source.height / h);
                let (cx, cy) = ((cols as f32 - 1.) * 0.5, (rows as f32 - 1.) * 0.5);
                let (sin, cos) = (v.rotation as f32).to_radians().sin_cos();
                let scale = 100. / v.zoom.max(1) as f32;
                for j in 0..rows {
                    let y = (j as f32 - cy - v.y as f32 * rows as f32 / 100.) * h as f32;
                    for i in 0..cols {
                        let x = (i as f32 - cx - v.x as f32 * cols as f32 / 100.) * w as f32;
                        let sx =
                            ((cos * x + sin * y) * scale / w as f32 + cx).round() as i32 as usize;
                        let sy =
                            ((-sin * x + cos * y) * scale / h as f32 + cy).round() as i32 as usize;
                        let index = if sx < cols && sy < rows {
                            let idx = (sy * cols + sx) as u32;
                            // Stable spatial mask, independent of frame time.
                            let hash = idx.wrapping_mul(0x9e3779b9);
                            if (hash ^ (hash >> 16)) % 100 < v.density as u32 {
                                idx
                            } else {
                                u32::MAX
                            }
                        } else {
                            u32::MAX
                        };
                        self.map.push(index)
                    }
                }
            }
        }
        let ramp = v.glyphs.text().as_bytes();
        let light = |c: u32| (c * v.brightness as u32 / 100).min(255);
        for i in 0..256 {
            self.channels[i] = light(i as u32) as u8;
            if !ramp.is_empty() {
                self.glyphs[i] = ramp[i * ramp.len() / 256]
            }
            if let Some([a, b, c]) = v.palette {
                let (from, to, f) = if i < 128 {
                    (a.0, b.0, i as u32)
                } else {
                    (b.0, c.0, i as u32 - 128)
                };
                let mix = |s: u32| {
                    light((((from >> s) & 255) * (127 - f) + ((to >> s) & 255) * f) / 127) << s
                };
                self.palette[i] = mix(16) | mix(8) | mix(0);
            }
        }
        self.style = Some(v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BLACK, scenes::SCENES, visual::Ramp};
    #[test]
    fn neutral_is_bit_exact_and_releases_scratch_storage() {
        let mut f = Frame::new(641, 363, 6);
        let mut reference = Frame::new(641, 363, 6);
        let mut painter = Painter::default();
        for s in SCENES {
            s.render(&mut reference, 2.);
            painter.draw(
                &mut f,
                Visual {
                    background: Color(0x112244),
                    zoom: 145,
                    glow: 90,
                    ..Default::default()
                },
                |g| s.render(g, 2.),
            );
            assert_ne!(reference.pixels(), f.pixels());
            painter.draw(&mut f, Visual::default(), |g| s.render(g, 2.));
            assert!(painter.0.is_none());
            assert_eq!(reference.pixels(), f.pixels())
        }
    }
    #[test]
    fn remaps_both_outputs_with_reusable_buffers() {
        let mut grid = Frame::for_grid(480, 270, 6);
        let mut cpu = Frame::new(480, 270, 6);
        let (mut gp, mut cp) = (Painter::default(), Painter::default());
        let v = Visual {
            palette: Some([Color(0x110012), Color(0xff6633), Color(0xffeecc)]),
            glyphs: Ramp::parse("01").unwrap(),
            rotation: 30,
            x: 5,
            y: -10,
            zoom: 120,
            density: 70,
            brightness: 140,
            ..Default::default()
        };
        let render = |f: &mut Frame| SCENES[3].render(f, 1.);
        gp.draw(&mut grid, v, render);
        let first = grid.grid.clone().unwrap();
        let map = gp.0.as_ref().unwrap().map.as_ptr();
        gp.draw(&mut grid, v, render);
        assert_eq!(map, gp.0.as_ref().unwrap().map.as_ptr());
        assert_eq!(first, grid.grid.as_ref().unwrap().as_slice());
        assert!(first.iter().any(|w| *w != 0));
        assert!(first.iter().all(|w| matches!(*w >> 24, 0 | 48 | 49)));
        cp.draw(&mut cpu, v, render);
        assert!(cpu.pixels().iter().any(|&p| p != BLACK));
        for (cell, word) in cpu.previous.iter().zip(first) {
            assert_eq!(cell.rgb, word & 0xffffff);
            assert_eq!(cell.glyph as u32, word >> 24)
        }
    }
}
