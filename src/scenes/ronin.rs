//! A still portrait under a field of windblown maple leaves.
use super::{
    Frame,
    canvas::{Canvas, Pose},
    hash, mix, noise,
};
use crate::{
    Cell,
    clip::{Clip, Fit},
    scenes::Scene,
};
use std::f32::consts::TAU;

const INK: u32 = 0x100d1b;
const ICE: u32 = 0xeeffff;
const RED: u32 = 0xff2341;
const GOLD: u32 = 0xffc562;
fn rand(i: u32) -> f32 {
    noise(hash(i))
}

// Older local editions carry all 16 frames. New editions store just this pose.
pub(super) fn pose(clip: &Clip) -> usize {
    10.min(clip.count() - 1)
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
        if let Some(clip) = Scene::Ronin.local_clip() {
            clip.render_fit(&mut base, pose(clip), fit);
        } else {
            fallback(&mut base);
        }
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

fn fallback(frame: &mut Frame) {
    let mut pixels = Vec::new();
    let mut c = Canvas::new(frame, &mut pixels);
    c.oval(0x470921, -80., 404., 372., 372.);
    c.oval(0xc60e31, -80., 404., 357., 357.);
    c.oval(0xf72e3a, -80., 404., 330., 330.);
    for i in 0..21 {
        let y = 130. + rand(i) * 560.;
        let x = rand(i + 62) * 1100. - 550.;
        c.line(0x8d0d28, (x, y), (x + 160., y), 6.);
    }
    for side in [-1., 1.] {
        c.pose = Pose::new(0., 0., 0., side);
        c.poly(
            0x190f21,
            &[
                0, 690, 390, 530, 374, 550, 660, 361, 820, 484, 830, 914, 0, 914,
            ],
        );
        c.poly(
            0x492138,
            &[425, 562, 665, 360, 803, 473, 654, 403, 560, 474, 584, 448],
        );
    }
    c.pose = Pose::new(-64., 445., 0., 1.);
    c.poly(
        0x980e30,
        &[
            0, 0, 246, -38, 357, -13, 523, -60, 749, -38, 581, -21, 410, 36, 282, 32, 460, 138,
            575, 146, 734, 116, 623, 187, 472, 199, 148, 80, 3, 92,
        ],
    );
    c.poly(
        0xff2749,
        &[
            110, 19, 263, -23, 373, -2, 528, -54, 731, -38, 538, -31, 411, 11, 289, 18, 421, 44,
        ],
    );
    c.pose = Pose::new(-64., 0., 0., 1.);
    c.poly(
        INK,
        &[
            -358, 910, -274, 592, -138, 471, -138, 284, 122, 255, 110, 436, 265, 530, 420, 908,
        ],
    );
    c.poly(
        0x44314a,
        &[
            -366, 910, -288, 594, -126, 473, -196, 595, -258, 649, -183, 609,
        ],
    );
    c.poly(0xa83549, &[-302, 603, -119, 466, -180, 536]);
    c.poly(
        0x641b38,
        &[
            107, 455, 281, 536, 355, 779, 302, 719, 383, 913, 295, 872, 208, 589,
        ],
    );
    c.poly(
        0xc01431,
        &[-150, 434, -7, 475, 147, 418, 197, 488, 32, 580, -148, 507],
    );
    c.poly(0xff5252, &[-151, 432, 1, 464, 155, 421, 42, 487, -72, 477]);
    c.poly(0x5e182c, &[-166, 479, 91, 515, 188, 465, 57, 560]);
    for i in 0..5 {
        let y = 540. + i as f32 * 45.;
        c.line(0x82374b, (157., y + 22.), (274., y), 14.);
        c.line(GOLD, (159., y + 22.), (179., y + 18.), 8.);
    }
    c.pose = Pose::new(-78., 220., -0.13, 1.);
    c.poly(0x381f30, &[-135, 82, 127, 58, 99, 181, 8, 232, -66, 209]);
    c.poly(
        INK,
        &[
            -147, 61, 131, 55, 90, 156, 121, 248, 74, 198, 82, 256, 40, 174, -101, 179, -126, 253,
            -119, 166, -202, 262, -151, 142,
        ],
    );
    c.line(RED, (-96., 143.), (-38., 153.), 15.);
    c.line(ICE, (-88., 143.), (-54., 148.), 6.);
    c.star(ICE, -63., 146., 22.);
    c.poly(
        INK,
        &[
            -343, 115, -64, -105, 71, -106, 360, 110, 295, 135, -249, 138,
        ],
    );
    for i in -12..=12 {
        let x = i as f32 * 26.;
        c.line(0x643043, (x * 0.18, -91.), (x, 110.), 8.);
    }
    c.poly(
        0xb45251,
        &[-358, 123, -68, -107, 56, -107, -45, -88, -217, 48],
    );
    c.line(0xff7260, (-355., 121.), (355., 118.), 10.);
    c.pose = Pose::new(-286., 796., -0.25, 1.);
    c.line(0x8b4960, (-299., 0.), (13., 0.), 35.);
    c.line(GOLD, (-4., -77.), (-4., 75.), 17.);
    c.poly(
        0xe54f66,
        &[4, -21, 570, -21, 994, -61, 919, -13, 508, 15, 4, 12],
    );
    c.poly(ICE, &[4, 1, 518, 0, 941, -37, 905, -14, 480, 16, 4, 11]);
    c.star(ICE, 441., -5., 42.);
    c.finish(frame);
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
            if let Some(clip) = Scene::Ronin.local_clip() {
                let mut expected = Frame::for_grid(1920, 1080, 6);
                clip.render_fit(&mut expected, pose(clip), fit);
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
