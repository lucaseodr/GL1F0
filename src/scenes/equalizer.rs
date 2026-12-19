use super::*;

pub(super) fn render(f: &mut Frame, t: f32) {
    let levels = std::array::from_fn(|i| {
        let x = i as f32;
        let a = (x * 0.38 + t * 2.2).sin();
        let b = (x * 0.83 - t * 3.3).cos();
        let c = (x * 2.12 + t * 1.5).sin();
        unit(0.54 + 0.18 * a + 0.17 * b + 0.08 * c + 0.09 * (t * 6.).cos())
    });
    spectrum(f, t, &levels)
}

pub fn spectrum(f: &mut Frame, t: f32, levels: &[f32; 32]) {
    let width = 1.64_f32
        .min(f.width as f32 / f.height.max(1) as f32 * 0.89)
        .max(0.1);
    let cols = f.width / f.font.w;
    let span =
        (cols as f32 * width * f.height.min(f.width) as f32 / f.width.max(1) as f32) as usize;
    let left = cols.saturating_sub(span) / 2;
    f.draw_indexed(|_, y, i, col| {
        let s = hash(i);
        if col < left || col >= left + span {
            return sky(t, s);
        }
        let pos = (col - left) * 32;
        let index = pos / span;
        if pos % span < 32 && span >= 96 {
            return Cell::default();
        }
        let level = levels[index];
        let v = 0.395 - y;
        let h = if v < 0. { -v * 1.9 } else { v };
        let top = level * 1.23 + 0.026;
        if h > top + 0.095 {
            return sky(t, s);
        }
        let base = mix(0x14ffb9, 0x4d4cff, index as f32 / 21.);
        let tint = mix(base, 0xff237e, (index as f32 - 19.) / 10.);
        if h > top {
            if (h - top - 0.066).abs() < 0.015 {
                return Cell::new(b'=', mix(tint, 0xffffff, 0.81));
            }
            return Cell::default();
        }
        let amount = if v >= 0. {
            0.61 + 0.38 * h / top
        } else {
            unit(0.68 + v * 1.42) * (0.6 + 0.38 * (h * 32. + t * 2.).cos())
        };
        let rgb = mix(
            0x040819,
            mix(tint, 0xffffff, 0.56 * (h / top).powi(3)),
            amount,
        );
        let glyph = if v < 0. {
            b'~'
        } else if h / top > 0.83 {
            b'#'
        } else if h / top > 0.55 {
            b'X'
        } else {
            b'='
        };
        Cell::new(glyph, rgb)
    })
}
