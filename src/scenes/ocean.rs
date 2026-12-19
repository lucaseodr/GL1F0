use super::*;

// Nearby samples share a sine table. Linear interpolation keeps the error
// below 0.000002 for a full cycle, including the wrap between endpoints.
fn wave(a: f32) -> f32 {
    use std::f32::consts::TAU;
    const N: usize = 2048;
    static TABLE: std::sync::OnceLock<[f32; N]> = std::sync::OnceLock::new();
    let table = TABLE.get_or_init(|| std::array::from_fn(|i| (i as f32 * TAU / N as f32).sin()));
    let pos = a * (N as f32 / TAU);
    let whole = pos as i32;
    let i = whole as usize & (N - 1);
    let next = whole.wrapping_add(if pos < 0. { -1 } else { 1 }) as usize & (N - 1);
    table[i] + (pos - whole as f32).abs() * (table[next] - table[i])
}

pub(super) fn render(f: &mut Frame, t: f32) {
    f.draw(|x, y, i| {
        let s = hash(i);
        let h = y + 0.14;
        let sun = x - 0.24;
        let radius = sun * sun + (h + 0.135).powi(2);
        if h <= 0. {
            if radius < 0.073 && ((-h * 32.).fract() > 0.16 || h < -0.22) {
                return ink(mix(0xff5f37, 0xfff6bb, -h * 2.9), 1.2, s);
            }
            let dusk = unit(1. + h * 1.36);
            let haze = 0.55 / (1. + radius * 6.);
            let sky_color = mix(0x28207b, 0xff5076, dusk);
            let streak = (h * 66. + x * 2. + t * 0.18).cos() * 0.07;
            let intensity = dusk * dusk * 0.75 + haze + streak;
            if intensity < 0.14 {
                return sky(t, s);
            }
            return ink(mix(sky_color, 0xffbd56, haze * 1.85), intensity, s);
        }
        // Intersect a perspective ray with the sea, then perturb its
        // reflection by slopes of crossing waves at different wavelengths.
        let z = 1. / (h + 0.065);
        let u = x * z;
        let swell = wave(z * 11. + u * 2.2 + t * 1.7);
        let chop = wave(z * 23. - u * 4.9 + t * 2.6 + swell + std::f32::consts::FRAC_PI_2);
        let ripple = wave(z * 53. + u * 12. - t * 3.7 + chop * 2.);
        let slope = swell * 0.44 + chop * 0.31 + ripple * 0.25;
        let path = (sun + h * (0.26 * chop + 0.1 * ripple)) / (0.13 + h * 0.53);
        let glint = unit(0.48 + slope + 0.47 * noise(s)) / (1. + path * path * 4.);
        let crest = unit((slope - 0.35) * 2.);
        let water = mix(0x1e39af, 0x55eaff, crest);
        let fire = mix(0xff3863, 0xfff6a1, glint * 1.4);
        let light = 0.25 + 0.24 * slope + crest * 0.37 + glint + 0.27 * unit(1. - h * 2.);
        ink(mix(water, fire, glint * 3. + unit(0.73 - h * 2.)), light, s)
    })
}
