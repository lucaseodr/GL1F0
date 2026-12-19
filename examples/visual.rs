//! CPU time to produce two packed ASCII grids. No display, GPU or user settings required.
use glifo::{
    Frame,
    painter::Painter,
    scenes::SCENES,
    visual::{Color, Ramp, Visual},
};
use std::{hint::black_box, time::Instant};

fn sample(mode: usize) -> f64 {
    let scenes = [SCENES[1], SCENES[4]];
    let mut frames = scenes.map(|_| Frame::for_grid(1920, 1080, 6));
    let mut painters = scenes.map(|_| Painter::default());
    let styles = [0, 1].map(|i| {
        if mode > i + 1 {
            Visual {
                palette: Some([0x32115f, 0xa568ff, 0x7ff9ff].map(Color)),
                background: Color(0x09091c),
                brightness: 115,
                glow: 62,
                zoom: 105,
                rotation: if i == 0 { -12 } else { 12 },
                density: 90,
                glyphs: Ramp::parse(".:+*#@").unwrap(),
                ..Default::default()
            }
        } else {
            Visual::default()
        }
    });
    let mut render = |t: f32| {
        for i in 0..2 {
            let draw = |f: &mut Frame| scenes[i].render(f, t);
            if mode == 0 {
                draw(&mut frames[i]);
            } else {
                painters[i].draw(&mut frames[i], black_box(styles[i]), draw);
            }
            black_box(&frames[i]);
        }
    };
    render(0.);
    let t = Instant::now();
    for k in 1..=120 {
        render(k as f32 / 24.)
    }
    t.elapsed().as_secs_f64() * 1000.
}

fn main() {
    let mut groups = [(); 4].map(|_| Vec::with_capacity(7));
    for round in 0..7 {
        for offset in 0..4 {
            let i = (offset + round) % 4;
            groups[i].push(sample(i));
        }
    }
    for (label, mut group) in ["direct", "default", "custom 1", "custom 2"]
        .into_iter()
        .zip(groups)
    {
        group.sort_unstable_by(f64::total_cmp);
        println!(
            "{label}: {:.2} ms, {:.3} ms/pair ({group:.2?})",
            group[3],
            group[3] / 120.
        );
    }
}
