use super::*;

// Store the bent disk coordinates once. The inner filaments orbit faster.
pub(super) struct Lens {
    phase: f32,
    speed: f32,
    flux: f32,
    color: u32,
}
impl Lens {
    fn new(x: f32, y: f32) -> Self {
        let u = 0.982 * x - 0.19 * y;
        let v = 0.19 * x + 0.982 * y;
        let r = (u * u + v * v).sqrt();
        let rim = (r - 0.43).abs();
        let bend = (0.28 - u * u * 0.63).max(0.).sqrt();
        let arc = (v + bend).abs().min((v - bend * 0.86).abs() + 0.06);
        let plane = (v - 0.057).abs();
        let width = 0.035 + 0.045 * u.abs();
        // Fade the far edge into the upper arc without clipping the foreground sheet.
        let disk = plane + unit(-v * 8.) * unit((0.64 - r) * 7.);
        let lane = disk.min(arc + unit((u.abs() - 0.63) * 6.));
        let distance = lane / width;
        let ring = 1. / (1. + rim * rim * 2900.);
        let energy = 1. / (1. + distance * distance);
        let light = (energy * (1.6 - 0.37 * u) * unit(1.8 - r) + ring * 1.35)
            * unit((r - 0.389) * 30. + unit((0.12 - plane) * 13.));
        let glow = if r < 0.396 && (plane > 0.105 || v < 0.) {
            0.
        } else {
            light
        };
        let heat = unit(1.32 - r * 0.55 - distance * 0.18 - u * 0.18);
        Self {
            flux: glow,
            phase: lane * 238. + r * 17. + u * 5.,
            speed: 2.2 / (r + 0.38),
            color: mix(
                mix(0xb71a25, 0xff8a2e, heat * 1.5),
                0xfff8d6,
                (heat - 0.54) * 2.2,
            ),
        }
    }
}
pub(super) fn render(f: &mut Frame, t: f32, lens: &mut Vec<Lens>) {
    let init = lens.is_empty();
    if init {
        lens.reserve(f.cell_count());
    }
    f.draw(|x, y, i| {
        if init {
            lens.push(Lens::new(x, y))
        }
        let a = &lens[i as usize];
        if a.flux < 0.06 {
            return if x * x + y * y < 0.16 {
                Cell::default()
            } else {
                sky(t, hash(i))
            };
        }
        let streak =
            0.85 + 0.26 * (a.phase - a.speed * t).sin() + 0.16 * (a.phase * 0.36 + t).sin();
        ink(a.color, a.flux * streak, hash(i))
    })
}
