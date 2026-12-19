use super::*;

pub(super) struct Tower {
    roof: f32,
    local: f32,
    neon: u32,
    rain: f32,
    seed: u32,
}
pub(super) fn render(f: &mut Frame, t: f32, city: &mut Vec<Tower>) {
    city.clear();
    city.extend(f.columns().enumerate().map(|(col, x)| {
        let pos = 100. + x * 6.6;
        let seed = hash(pos.floor() as u32);
        let sign = [0xff2381, 0x00e8ff, 0xff634c, 0x994aff][seed as usize % 4];
        Tower {
            roof: 0.105 - (0.21 + 0.59 * unit(x.abs() - 0.09)) * noise(seed),
            local: pos.fract(),
            neon: sign,
            seed,
            rain: noise(hash(col as u32)) * 15. + t * (1.4 + noise(hash(col as u32 + 333)) * 1.6),
        }
    }));
    f.draw_indexed(|x, y, i, j| {
        let a = &city[j];
        let s = hash(i);
        let rain = (a.rain - y).rem_euclid(2.1);
        if rain < 0.045 {
            return Cell::new(b'|', if rain < 0.012 { 0xb2fbff } else { 0x4970bb });
        }
        let water = y > 0.29;
        let h = if water {
            0.58 - y + 0.046 * (y * 89. + t * 2.8 + x * 8.).sin() + 0.076 * noise(s)
        } else {
            y
        };
        let moon = (x + 0.22).powi(2) + (h + 0.35).powi(2);
        let spire = (x - 0.16).abs();
        let width = 0.01 + 0.21 * (h + 0.63).max(0.).powi(2);
        let (color, mut intensity) = if h > a.roof {
            let floor = ((h - a.roof) * 37.).fract();
            let line = a.local < 0.09 || (h - a.roof) < 0.019;
            let panel = a.local > 0.67 && a.local < 0.89 && h < a.roof + 0.26;
            if line || panel {
                (
                    a.neon,
                    if line {
                        0.72
                    } else {
                        0.95 + 0.17 * (h * 57. + t).cos()
                    },
                )
            } else if floor < 0.52 && (a.local * 6.).fract() < 0.64 && hash(i ^ a.seed) % 5 < 3 {
                (mix(a.neon, 0xffeedf, noise(s)), 0.78)
            } else {
                (0x2c2171, 0.2)
            }
        } else if (-0.78..0.21).contains(&h)
            && (spire < width
                || (spire < width + 0.044
                    && ((h + 0.33).abs() < 0.024 || (h + 0.12).abs() < 0.024)))
        {
            (
                if (h * 13.).cos() > 0.5 {
                    0xffefd1
                } else {
                    0xff3522
                },
                1.,
            )
        } else if h > -0.32 * noise(hash((200. + x * 17.) as u32)) {
            (0x5a4aca, 0.51)
        } else if moon < 0.128 {
            (
                mix(0xff2376, 0xffbc8e, -h),
                if (h * 47.).cos() > 0.88 && h > -0.34 {
                    0.38
                } else {
                    1.
                },
            )
        } else {
            (
                mix(0x292181, 0xe01bb0, 0.88 + h),
                0.24 + 0.33 * (h + 0.85) + 0.17 / (1. + moon * 4.),
            )
        };
        if water {
            intensity *= 0.54 + 0.32 * (y * 156. + x + t * 4.).cos() + noise(s) * 0.28
        }
        ink(color, intensity, s)
    })
}
