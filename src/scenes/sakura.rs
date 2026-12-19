use super::*;

#[derive(Default)]
pub(super) struct Garden {
    layer: Vec<Cell>,
    petals: Vec<u8>,
    cols: usize,
    rows: usize,
    dx: f32,
    dy: f32,
}
impl Garden {
    fn index(&self, x: f32, y: f32) -> Option<usize> {
        let i = (x * self.dx + self.cols as f32 * 0.5).floor() as i32 as usize;
        let j = (y * self.dy + self.rows as f32 * 0.5).floor() as i32 as usize;
        if i < self.cols && j < self.rows {
            Some(j * self.cols + i)
        } else {
            None
        }
    }

    fn branch(&mut self, from: (f32, f32), angle: f32, len: f32, depth: u32, seed: u32) {
        let (dx, dy) = angle.sin_cos();
        let end = (from.0 + len * dx, from.1 - len * dy);
        let steps = (len * self.dx * 2.) as usize;
        for k in 0..=steps {
            let u = k as f32 / steps.max(1) as f32;
            let x = from.0 + dx * u * len + (u * std::f32::consts::PI).sin() * len * 0.073;
            let y = from.1 - dy * u * len;
            let width = (len * 0.14 * (1.12 - u * 0.35) * self.dx) as i32;
            for off in -width..=width {
                if let Some(i) = self.index(x + off as f32 / self.dx, y) {
                    self.layer[i] = ink(
                        if off == width { 0xff8879 } else { 0x6d2949 },
                        0.64,
                        hash(i as u32),
                    )
                }
            }
        }
        if depth == 0 {
            for k in 0..130 {
                let s = hash(seed ^ k);
                let r = 0.119 * noise(s).sqrt();
                let a = noise(s >> 16) * std::f32::consts::TAU;
                if let Some(i) = self.index(end.0 + r * a.cos() * 1.31, end.1 + r * a.sin() * 0.76)
                {
                    let hue = noise(hash(s));
                    self.layer[i] = ink(mix(0xe11662, 0xffecdc, hue), 0.59 + hue * 0.57, s)
                }
            }
        } else {
            for (n, delta) in [-0.57, 0.58].into_iter().enumerate() {
                let child = hash(seed.wrapping_add(n as u32));
                let tilt = angle * 0.78 + delta + 0.51 * (noise(child) - 0.5);
                self.branch(
                    end,
                    tilt,
                    len * (0.61 + noise(child >> 16) * 0.20),
                    depth - 1,
                    child,
                );
            }
        }
    }
}
pub(super) fn render(f: &mut Frame, t: f32, g: &mut Garden) {
    if g.layer.is_empty() {
        let scale = f.width.min(f.height) as f32 * 0.5;
        g.dx = scale / f.font.w as f32;
        g.dy = scale / f.font.h as f32;
        g.cols = f.width / f.font.w;
        g.rows = f.height / f.font.h;
        g.layer.reserve(f.cell_count());
        g.petals.resize(f.cell_count(), 0);
        // Paint the night sky, moon and hill before growing the silhouette.
        for j in 0..g.rows {
            let y = (j as f32 + 0.5 - g.rows as f32 * 0.5) / g.dy;
            for x in f.columns() {
                let s = hash(g.layer.len() as u32);
                let d = (x - 0.57).powi(2) + (y + 0.23).powi(2);
                let hill = 0.57 + 0.16 * (x * 2.3).sin() + noise(s) * 0.04;
                let cell = if y > hill {
                    ink(0xb6285a, unit(0.68 - 5. * (y - hill)) * noise(s), s)
                } else if d < 0.188 {
                    ink(0xffdec3, 1., s)
                } else {
                    ink(
                        mix(0x202161, 0xff596b, unit(y + 0.34)),
                        0.14 + 0.4 / (1. + d * 3.) + 0.22 * unit(y + 0.3),
                        s,
                    )
                };
                g.layer.push(cell)
            }
        }
        g.branch((-0.52, 0.55), -0.2, 0.422, 6, 71);
        g.branch((-0.59, 0.24), 0.88, 0.36, 5, 21);
    }
    g.petals.fill(0);
    for n in 0..176 {
        let s = hash(n);
        let phase = t * (0.18 + noise(s) * 0.23) + 13. * noise(s >> 16);
        let x =
            (noise(hash(s)) * 4. + phase * 0.67 + 0.17 * (phase * 4.).cos()).rem_euclid(4.) - 2.;
        if let Some(i) = g.index(x, phase.rem_euclid(2.) - 1.) {
            g.petals[i] = if (phase * 9.).sin() > 0. { b'*' } else { b'~' };
        }
    }
    f.draw(|_, _, i| {
        let i = i as usize;
        if g.petals[i] != 0 {
            Cell::new(g.petals[i], 0xffbfd7)
        } else {
            g.layer[i]
        }
    })
}
