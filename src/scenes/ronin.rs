//! A still portrait under a field of windblown maple leaves.
use super::{Frame, hash, mix, noise};
use crate::{Cell, clip::Fit, scenes::Scene};
use std::f32::consts::TAU;

fn rand(i: u32) -> f32 {
    noise(hash(i))
}

#[derive(Default)]
pub(super) struct Layer {
    fit: Option<Fit>,
    portrait: Vec<u32>,
    raster: Vec<u32>,
}

pub(super) fn render(frame: &mut Frame, time: f32, fit: Fit, cache: &mut Layer) {
    let (w, h) = (frame.width / frame.font.w, frame.height / frame.font.h);
    if w == 0 || h == 0 {
        return;
    }
    // Pitch and surface size are fixed for the lifetime of this cache.
    if cache.fit != Some(fit) {
        let mut base = Frame::for_grid(frame.width, frame.height, frame.pitch());
        Scene::Ronin
            .built_in_clip()
            .unwrap()
            .render_fit(&mut base, 0, fit);
        cache.portrait = base.grid.unwrap();
        cache.fit = Some(fit);
    }
    let aspect = frame.font.h as f32 / frame.font.w as f32;
    if let Some(grid) = &mut frame.grid {
        grid.copy_from_slice(&cache.portrait);
        leaves(grid, w, h, aspect, time);
    } else {
        cache.raster.clone_from(&cache.portrait);
        leaves(&mut cache.raster, w, h, aspect, time);
        frame.draw(|_, _, i| {
            let pixel = cache.raster[i as usize];
            Cell::new((pixel >> 24) as u8, pixel & 0xffffff)
        })
    }
}

// The template is sampled in local leaf coordinates. A narrow centre vein
// and stem make the silhouette legible even when the leaf rolls edge-on.
const MAPLE: [&[u8; 17]; 15] = [
    b"        +        ",
    b"       +@+       ",
    b"       ##+       ",
    b"  +   +###+   +  ",
    b"  +#++##@##++#+  ",
    b"   +###@@####+   ",
    b"   +####@####+   ",
    b"++  +###@###+  ++",
    b" +######@######+ ",
    b"  +#####@#####+  ",
    b"    +###@###+    ",
    b"   +++  |  +++   ",
    b"        |        ",
    b"        |        ",
    b"         |       ",
];

fn leaves(grid: &mut [u32], w: usize, h: usize, aspect: f32, time: f32) {
    let phase = time.rem_euclid(16.) / 16.;
    let width = w as f32;
    let height = h as f32 * aspect;
    let count = (10. * width / height).round().clamp(9., 56.) as u32;
    for i in 0..count {
        let depth = rand(i + 420);
        let travel = if depth > 0.68 { 2. } else { 1. };
        let progress = (phase * travel + rand(i + 79)).fract();
        let flutter = TAU * (phase * 3. + rand(i + 130));
        let radius = (height * (0.017 + 0.047 * depth * depth)).max(1.6);
        let x = progress * (width + 4. * radius) - 2. * radius;
        let y = height
            * (rand(i + 90) * 0.94 - 0.15
                + 0.36 * progress
                + 0.057 * flutter.sin()
                + 0.023 * (flutter * 2. + depth).sin());
        let angle = TAU * (rand(i + 225) + phase * travel) + 0.61 * flutter.sin();
        let (sin, cos) = angle.sin_cos();
        let roll = (flutter + angle).cos().abs();
        let scale = 0.38 + 0.62 * roll;
        let light = 0.47 + 0.37 * depth + 0.16 * roll;
        let body = mix(0, 0xff2132, light);
        let edge = mix(0, 0xff5031, light);
        let vein = mix(0, 0xff9750, light);
        // Bound work to each moving sprite, even in wide panoramas.
        let span = 1.5 * radius;
        for row in ((y - span) / aspect) as usize..(((y + span) / aspect).ceil() as usize).min(h) {
            let dy = (row as f32 + 0.5) * aspect - y;
            for col in (x - span) as usize..((x + span).ceil() as usize).min(w) {
                let dx = col as f32 + 0.5 - x;
                let u = 8.5 + (cos * dx + sin * dy) * 8.5 / (scale * radius);
                let v = 7.5 + (cos * dy - sin * dx) * 7.5 / radius;
                if !(0.0..17.).contains(&u) || !(0.0..15.).contains(&v) {
                    continue;
                }
                let glyph = MAPLE[v as usize][u as usize];
                let color = match glyph {
                    b' ' => continue,
                    b'@' => vein,
                    b'+' => edge,
                    _ => body,
                };
                let p = &mut grid[row * w + col];
                // Distant leaves pass behind the figure.
                if depth < 0.55 && *p & 0xffffff != 0 {
                    continue;
                }
                *p = (glyph as u32) << 24 | color;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_leaves_move_and_the_portrait_is_reused() {
        let mut layer = Layer::default();
        let mut frame = Frame::for_grid(1920, 1080, 6);
        for fit in Fit::ALL {
            render(&mut frame, 0., fit, &mut layer);
            let base = layer.portrait.clone();
            let ptr = layer.portrait.as_ptr();
            {
                let clip = Scene::Ronin.built_in_clip().unwrap();
                let mut expected = Frame::for_grid(1920, 1080, 6);
                clip.render_fit(&mut expected, 0, fit);
                assert!(expected.grid.unwrap() == base);
            }
            let start = frame.grid.clone().unwrap();
            for t in [0.1, 1., 3.5, 8., 12., 15.99, 16.] {
                render(&mut frame, t, fit, &mut layer);
                assert_eq!(layer.portrait.as_ptr(), ptr);
                assert!(base == layer.portrait);
                let actual = frame.grid.as_ref().unwrap();
                let changed = actual.iter().zip(&base).filter(|(a, b)| a != b).count();
                assert!((1..base.len() / 20).contains(&changed));
                assert_eq!(actual == &start, t == 16.);
            }
        }
    }
}
