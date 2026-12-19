//! Six Seven. Original animated cel art sampled directly into ASCII cells.
mod gesture;
mod portrait;

use super::{Frame, canvas, hash, mix, noise};
use canvas::{Canvas, Pose};
use std::f32::consts::TAU;

const INK: u32 = 0x100c21;
const SKIN: u32 = 0xffdfc9;
const WHITE: u32 = 0xfffaff;
const PINK: u32 = 0xff4897;
const BLUE: u32 = 0x3decff;

fn accent(side: f32) -> u32 {
    if side < 0. { PINK } else { BLUE }
}

pub(super) fn render(frame: &mut Frame, time: f32, pixels: &mut Vec<u32>) {
    let phase = time.rem_euclid(4.) * (TAU / 4.);
    let beat = 3. * phase;
    let mut c = Canvas::new(frame, pixels);
    backdrop(&mut c, phase, beat);
    portrait::hair_back(&mut c, beat, phase);
    portrait::hoodie(&mut c, beat);
    portrait::head(&mut c, beat, phase);
    for s in [-1., 1.] {
        gesture::draw(&mut c, s, beat);
    }
    c.finish(frame);
}

fn backdrop(c: &mut Canvas, phase: f32, beat: f32) {
    // Glowing broken arcs and rising embers continue into wide panoramas.
    for side in [-1., 1.] {
        let glow = accent(side);
        c.pose = Pose::new(0., 0., 0., side);
        for i in 0..60 {
            let a = i as f32 * 0.052 - 1.54;
            let r = 399. + 9. * (a * 6. + beat).cos();
            let (sin, cos) = a.sin_cos();
            let paint = mix(0x1d143e, glow, 0.14 + 0.18 * (a * 3. - beat).cos());
            c.line(
                paint,
                (r * cos, 434. + r * sin),
                ((r + 9.) * cos, 434. + (r + 9.) * sin),
                6.,
            );
        }
        for i in 0..160 {
            let k = hash(i);
            let x = 60. + noise(k) * 1540.;
            let y = (noise(hash(k)) * 920. - phase * 920. / TAU).rem_euclid(920.) - 10.;
            let r = (phase * 2. + i as f32 * 13.).sin() * 0.5 + 0.5;
            let color = mix(0x3b1e55, glow, r * 0.85);
            if i % 15 == 0 {
                c.star(color, x, y, 6. + r * 10.);
            } else {
                c.oval(color, x, y, 3., 3.);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn loop_is_seamless_and_reuses_storage() {
        let mut frame = Frame::for_grid(1920, 1080, 6);
        let mut scratch = vec![];
        render(&mut frame, 0., &mut scratch);
        let start = frame.grid.clone();
        let ptr = scratch.as_ptr();
        render(&mut frame, 2., &mut scratch);
        assert_ne!(frame.grid, start);
        render(&mut frame, 4., &mut scratch);
        assert_eq!(frame.grid, start);
        assert_eq!(scratch.as_ptr(), ptr);
    }
}
