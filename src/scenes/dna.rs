use super::*;

pub(super) fn render(f: &mut Frame, t: f32) {
    f.draw(|x, y, i| {
        let u = 0.956 * x - 0.292 * y;
        let v = x * 0.292 + y * 0.956;
        let s = hash(i);
        if v.abs() > 0.62 {
            return sky(t, s);
        }
        let phase = u * 4.38 + t * 1.05;
        let (sin, cos) = phase.sin_cos();
        let a = 0.4 * sin;
        let slope = (1. + 3.06 * cos * cos).sqrt();
        let mut best = 0.;
        let mut color = 0;
        for (offset, z, c) in [(a, cos, 0x21eeff), (-a, -cos, 0xff298e)] {
            let d = (v - offset) / (slope * (0.036 + 0.011 * z));
            let light = (0.83 + 0.32 * z) / (1. + d * d);
            if light > best {
                best = light;
                color = mix(c, 0xffffff, unit(light - 0.59) * 1.64)
            }
        }
        let rung = ((u * 8.1 + 0.5).rem_euclid(1.) - 0.5).abs();
        if v.abs() < a.abs() && rung < 0.14 && best < 0.66 {
            let tint = mix(0xff70ae, 0x67ffff, 0.5 + 0.5 * v / a);
            return Cell::new(if rung < 0.09 { b'|' } else { b':' }, tint);
        }
        if best < 0.074 {
            sky(t, s)
        } else {
            ink(color, best, s)
        }
    })
}
