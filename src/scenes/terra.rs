use super::*;

// Coarse coastlines in degrees. Rasterize scanlines once, then rotate the
// sphere by offsetting the longitude lookup, with separate cloud advection.
const LAND: &[&[(i16, i16)]] = &[
    &[
        (-168, 66),
        (-135, 72),
        (-90, 74),
        (-58, 55),
        (-80, 34),
        (-81, 23),
        (-91, 30),
        (-88, 17),
        (-77, 9),
        (-88, 11),
        (-111, 25),
        (-126, 49),
        (-154, 62),
    ],
    &[
        (-81, 8),
        (-62, 12),
        (-48, 1),
        (-35, -6),
        (-45, -24),
        (-56, -32),
        (-68, -56),
        (-75, -45),
        (-70, -18),
        (-82, -5),
    ],
    &[(-72, 80), (-26, 84), (-21, 72), (-46, 59)],
    &[
        (-18, 15),
        (-7, 36),
        (11, 37),
        (32, 31),
        (43, 13),
        (52, 11),
        (40, -8),
        (34, -24),
        (19, -36),
        (10, -19),
        (9, 3),
        (-15, 5),
    ],
    &[
        (-9, 36),
        (-9, 45),
        (3, 50),
        (19, 70),
        (38, 66),
        (70, 74),
        (116, 73),
        (178, 65),
        (145, 48),
        (119, 36),
        (107, 6),
        (95, 21),
        (79, 7),
        (68, 24),
        (57, 23),
        (47, 14),
        (35, 34),
        (25, 42),
        (12, 39),
    ],
    &[
        (111, -23),
        (122, -13),
        (143, -11),
        (155, -27),
        (143, -39),
        (130, -31),
        (116, -35),
    ],
    &[(46, -13), (51, -17), (45, -27)],
    &[(-9, 50), (-5, 59), (2, 52)],
    &[(129, 30), (145, 46), (140, 33)],
];
#[derive(Default)]
pub(super) struct Globe {
    land: Vec<bool>,
    projection: Vec<[f32; 3]>,
}
impl Globe {
    fn build(&mut self) {
        self.land.resize(720 * 360, false);
        let mut ends = Vec::new();
        for poly in LAND {
            for row in 0..360 {
                let lat = 90. - row as f32 * 0.5;
                ends.clear();
                let mut prev = poly[poly.len() - 1];
                for &(x, y) in *poly {
                    if (y as f32 > lat) != (prev.1 as f32 > lat) {
                        let lon =
                            x as f32 + (prev.0 - x) as f32 * (lat - y as f32) / (prev.1 - y) as f32;
                        ends.push(((lon + 180.) * 2.) as usize)
                    }
                    prev = (x, y)
                }
                ends.sort_unstable();
                for pair in ends.as_chunks::<2>().0 {
                    self.land[row * 720 + pair[0]..row * 720 + pair[1]].fill(true)
                }
            }
        }
    }
}
pub(super) fn render(f: &mut Frame, t: f32, g: &mut Globe) {
    let init = g.land.is_empty();
    if init {
        g.build();
        g.projection.reserve(f.cell_count());
    }
    let (sin, cos) = (t * 0.26 + 0.38).sin_cos();
    let moon = (1.29 * cos, -0.38 * sin - 0.17 * cos);
    f.draw(|x, y, i| {
        let s = hash(i);
        let u = (0.966 * x - 0.259 * y) / 0.735;
        let v = (0.259 * x + 0.966 * y) / 0.735;
        let d = u * u + v * v;
        if init {
            let z = (1. - d).max(0.).sqrt();
            g.projection.push(if d < 1. {
                [u.atan2(z).to_degrees(), v.asin().to_degrees(), z]
            } else {
                [0.; 3]
            });
        }
        let (mx, my) = (x - moon.0, y - moon.1);
        let m = mx * mx + my * my;
        if m < 0.012 && (sin > 0. || d > 1.) {
            return ink(
                0xfff1d9,
                0.29 + (0.012 - m).sqrt() * 6. - mx * 6. - my * 4.,
                s,
            );
        }
        if d >= 1. {
            return if d < 1.25 {
                ink(0x43baff, 0.9 / (1. + (d - 1.) * 30.), s)
            } else {
                sky(t, s)
            };
        }
        let [lon, lat, z] = g.projection[i as usize];
        let a = lon + t * 8. - 32.;
        let b = lat + (a * 0.33).sin() * 1.6 + noise(s) * 1.2;
        let col = ((a + (b * 0.41).sin() * 2. + 180.) * 2.).rem_euclid(720.) as usize % 720;
        let row = ((b + 90.) * 2.) as usize;
        let land = g.land[row.min(359) * 720 + col];
        let sun = unit(z * 0.74 - x * 0.98 - y * 0.6 + 0.15);
        let clouds = (b * 0.51 + (a * 0.16 + t * 0.31).sin() * 2.4).sin()
            + (a * 0.29 + t * 0.7 + b * 0.14).sin();
        let base = if b.abs() > 71. {
            0xeafaff
        } else if land {
            mix(0x2bd997, 0xf8cd6d, 1. - (b.abs() - 22.).abs() * 0.062)
        } else {
            mix(
                0x1439cc,
                0x10c5ff,
                0.4 + 0.43 * (a * 0.095 + b * 0.05).sin(),
            )
        };
        let rim = (1. - z).powi(3);
        let cloud = unit((clouds - 1.22) * 1.6);
        let color = mix(mix(base, 0xf1fdff, cloud), 0xa5ffff, rim);
        if land && sun < 0.23 && s.is_multiple_of(21) {
            return Cell::new(b'+', 0xffb548);
        }
        ink(color, 0.1 + sun * (0.75 + cloud * 0.26) + rim * 0.95, s)
    })
}
