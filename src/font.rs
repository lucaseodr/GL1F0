// Original 5×7 monospace glyphs, MSB on the left. The atlas includes spacing.
// Only these printable ASCII characters can leave a mark on the wallpaper.
pub(crate) const FONT: &[(u8, [u8; 7])] = &[
    (b'.', [0, 0, 0, 0, 0, 6, 6]),
    (b':', [0, 6, 6, 0, 0, 6, 6]),
    (b'-', [0, 0, 0, 31, 0, 0, 0]),
    (b'=', [0, 0, 31, 0, 31, 0, 0]),
    (b'+', [0, 4, 4, 31, 4, 4, 0]),
    (b'*', [0, 21, 14, 31, 14, 21, 0]),
    (b'~', [0, 0, 9, 22, 0, 0, 0]),
    (b'/', [1, 1, 2, 4, 8, 16, 16]),
    (b'|', [4, 4, 4, 4, 4, 4, 4]),
    (b'x', [0, 0, 17, 10, 4, 10, 17]),
    (b'o', [0, 0, 14, 17, 17, 17, 14]),
    (b'O', [14, 17, 17, 17, 17, 17, 14]),
    (b'0', [14, 17, 19, 21, 25, 17, 14]),
    (b'1', [4, 12, 4, 4, 4, 4, 14]),
    (b'8', [14, 17, 17, 14, 17, 17, 14]),
    (b'X', [17, 17, 10, 4, 10, 17, 17]),
    (b'A', [14, 17, 17, 31, 17, 17, 17]),
    (b'W', [17, 17, 17, 21, 21, 21, 10]),
    (b'M', [17, 27, 21, 21, 17, 17, 17]),
    (b'%', [25, 25, 2, 4, 8, 19, 19]),
    (b'#', [10, 10, 31, 10, 31, 10, 10]),
    (b'@', [14, 17, 23, 21, 23, 16, 15]),
];

pub struct Atlas {
    pub w: usize,
    pub h: usize,
    masks: Vec<u32>,
}

impl Atlas {
    pub fn new(w: usize) -> Self {
        let w = w.clamp(3, 24);
        let h = w * 3 / 2;
        let mut masks = vec![0; 128 * w * h];
        for &(ch, rows) in FONT {
            let base = ch as usize * w * h;
            for (y, bits) in rows.into_iter().enumerate() {
                for x in 0..5 {
                    if bits & (16 >> x) == 0 {
                        continue;
                    }
                    let px = x * w / 6;
                    let py = y * h / 9;
                    for j in py..((y + 1) * h / 9).max(py + 1) {
                        let at = base + j * w;
                        masks[at + px..at + ((x + 1) * w / 6).max(px + 1)].fill(u32::MAX);
                    }
                }
            }
        }
        Self { w, h, masks }
    }

    pub fn mask(&self, ch: u8) -> &[u32] {
        &self.masks[ch.min(127) as usize * self.w * self.h..]
    }

    // A tiny falloff map per glyph. MAX marks solid ink, 0..128 is the halo.
    // Calculated only when glow is enabled, never in the frame loop.
    pub fn add_halo(&mut self) {
        let (w, h) = (self.w, self.h);
        let radius = (w / 3).max(1) as i32;
        for &(glyph, _) in FONT {
            let base = glyph as usize * w * h;
            let mask = &mut self.masks[base..base + w * h];
            for i in 0..mask.len() {
                if mask[i] != u32::MAX {
                    continue;
                }
                let (x, y) = ((i % w) as i32, (i / w) as i32);
                for dy in -radius..=radius {
                    for dx in -radius..=radius {
                        let (tx, ty) = ((x + dx) as usize, (y + dy) as usize);
                        if tx < w && ty < h {
                            let value = (128 * radius * radius
                                / (radius * radius + 4 * (dx * dx + dy * dy)))
                                as u32;
                            let out = &mut mask[ty * w + tx];
                            *out = (*out).max(value);
                        }
                    }
                }
            }
        }
    }
}
