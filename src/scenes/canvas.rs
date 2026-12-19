//! Each character samples a 2×2 patch. Coordinates are in a 1600×900
//! drawing with x = 0 on the centre line. Only the active scene needs a buffer.
use super::{Cell, Frame, hash};

type Point = (f32, f32);

#[derive(Clone, Copy)]
pub(super) struct Pose {
    origin: Point,
    cos: f32,
    sin: f32,
    side: f32,
}

impl Pose {
    pub fn new(x: f32, y: f32, angle: f32, side: f32) -> Self {
        let (sin, cos) = angle.sin_cos();
        Self {
            origin: (x, y),
            cos,
            sin,
            side,
        }
    }
    pub fn at(self, x: f32, y: f32) -> Point {
        (
            self.origin.0 + self.side * (self.cos * x - self.sin * y),
            self.origin.1 + self.sin * x + self.cos * y,
        )
    }
}

pub(super) struct Canvas<'a> {
    pixels: &'a mut [u32],
    width: usize,
    height: usize,
    scale: Point,
    offset: Point,
    pub pose: Pose,
}

impl<'a> Canvas<'a> {
    pub fn new(frame: &Frame, pixels: &'a mut Vec<u32>) -> Self {
        let pitch = frame.pitch();
        let h = pitch * 3 / 2;
        let width = frame.width / pitch * 2;
        let height = frame.height / h * 2;
        pixels.resize(width * height, 0);
        pixels.fill(0);
        let zoom = (frame.width as f32 / 1490.).min(frame.height as f32 / 900.);
        let scale = (2. * zoom / pitch as f32, 2. * zoom / h as f32);
        Self {
            pixels,
            width,
            height,
            scale,
            offset: (width as f32 * 0.5, height as f32 * 0.5 - 450. * scale.1),
            pose: Pose::new(0., 0., 0., 1.),
        }
    }

    fn point(&self, x: f32, y: f32) -> Point {
        let (x, y) = self.pose.at(x, y);
        (
            x * self.scale.0 + self.offset.0,
            y * self.scale.1 + self.offset.1,
        )
    }

    // Compact pairs of x,y vertices, filled with the even-odd rule.
    pub fn poly(&mut self, color: u32, xy: &[i16]) {
        let mut v = [(0., 0.); 48];
        let n = xy.len() / 2;
        debug_assert_eq!(xy.len() % 2, 0);
        for (p, q) in v[..n].iter_mut().zip(xy.as_chunks::<2>().0) {
            *p = self.point(q[0] as f32, q[1] as f32);
        }
        self.fill(color, &v[..n]);
    }

    fn fill(&mut self, color: u32, v: &[Point]) {
        let mut lo = self.height as f32;
        let mut hi = 0f32;
        for p in v {
            lo = lo.min(p.1);
            hi = hi.max(p.1);
        }
        for row in lo.round() as usize..(hi.round() as usize).min(self.height) {
            let y = row as f32 + 0.5;
            let mut cuts = [0usize; 48];
            let mut count = 0;
            let mut a = v[v.len() - 1];
            for &b in v {
                if (a.1 > y) != (b.1 > y) {
                    let x = a.0 + (y - a.1) * (b.0 - a.0) / (b.1 - a.1);
                    let x = (x.round() as usize).min(self.width);
                    let mut i = count;
                    while i > 0 && cuts[i - 1] > x {
                        cuts[i] = cuts[i - 1];
                        i -= 1;
                    }
                    cuts[i] = x;
                    count += 1;
                }
                a = b;
            }
            let start = row * self.width;
            for pair in cuts[..count].as_chunks::<2>().0 {
                self.pixels[start + pair[0]..start + pair[1]].fill(color);
            }
        }
    }

    pub fn oval(&mut self, color: u32, x: f32, y: f32, rx: f32, ry: f32) {
        let (x, y) = self.point(x, y);
        let (w, h) = (rx * self.scale.0, ry * self.scale.1);
        for row in (y - h).round() as usize..((y + h).round() as usize).min(self.height) {
            let t = (row as f32 + 0.5 - y) / h;
            let dx = w * (1. - t * t).max(0.).sqrt();
            let left = ((x - dx).round() as usize).min(self.width);
            let right = ((x + dx).round() as usize).min(self.width);
            let start = row * self.width;
            self.pixels[start + left..start + right].fill(color);
        }
    }

    pub fn line(&mut self, color: u32, a: Point, b: Point, width: f32) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let k = width * 0.5 / (dx * dx + dy * dy).sqrt().max(0.001);
        let (x, y) = (-dy * k, dx * k);
        self.fill(
            color,
            &[
                self.point(a.0 + x, a.1 + y),
                self.point(a.0 - x, a.1 - y),
                self.point(b.0 - x, b.1 - y),
                self.point(b.0 + x, b.1 + y),
            ],
        );
    }

    pub fn star(&mut self, color: u32, x: f32, y: f32, r: f32) {
        let p = r * 0.23;
        self.fill(
            color,
            &[
                self.point(x, y - r * 1.3),
                self.point(x + p, y - p),
                self.point(x + r, y),
                self.point(x + p, y + p),
                self.point(x, y + r * 1.3),
                self.point(x - p, y + p),
                self.point(x - r, y),
                self.point(x - p, y - p),
            ],
        );
    }

    pub fn finish(&self, frame: &mut Frame) {
        let w = self.width;
        frame.draw_indexed(|_, _, i, col| {
            let j = (i as usize - col) * 4 + col * 2;
            let rgb = |k: usize| (self.pixels[k] >> 2) & 0x3f3f3f;
            let color = rgb(j) + rgb(j + 1) + rgb(j + w) + rgb(j + w + 1);
            if color == 0 {
                return Cell::default();
            }
            let peak = (color >> 16).max((color >> 8) & 255).max(color & 255);
            let grain = hash(i) >> 29;
            let ramp = b".:-*oxO0XAMW88#MW@#@";
            let density = (peak * 14 / 255 + grain).min(19) as usize;
            Cell::new(ramp[density], color)
        });
    }
}
