use super::*;

pub(super) struct Stream {
    head: f32,
    length: f32,
    color: u32,
    depth: f32,
}
pub(super) fn render(f: &mut Frame, t: f32, columns: &mut Vec<Stream>) {
    const CODE: &[u8] = b"01081X0+:M~|%/oO.A0W*";
    columns.clear();
    columns.extend(f.columns().enumerate().map(|(i, _)| {
        let s = hash(i as u32);
        let depth = noise(s);
        Stream {
            head: (noise(s >> 16) * 4. + t * (0.22 + depth * 0.88)).rem_euclid(2.4),
            length: 0.29 + noise(hash(s)) * 1.03,
            color: mix(0x079476, 0x25ff64, depth),
            depth,
        }
    }));
    f.draw_indexed(|_, y, i, col| {
        let c = &columns[col];
        let d = (c.head - y).rem_euclid(1.2 + 1.2 * (c.depth > 0.36) as u8 as f32);
        if d > c.length {
            return Cell::default();
        }
        let s = hash(i);
        let tick = (t * (1. + (s % 7) as f32)) as u32;
        let ch = CODE[hash(s ^ tick) as usize % CODE.len()];
        let power = (1. - d / c.length) * (0.23 + c.depth) * (0.46 + noise(s) * 0.69);
        let rgb = if d < 0.042 {
            mix(0x75ffaf, 0xffffff, 1. - d * 24.)
        } else {
            c.color
        };
        Cell::new(ch, mix(0x03100e, rgb, power + unit(1. - d * 8.) * c.depth))
    })
}
