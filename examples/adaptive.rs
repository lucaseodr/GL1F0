//! Reproducible CPU workload for two 1080p outputs, with no desktop side effects.
use glifo::{
    Frame,
    scenes::SCENES,
    settings::{FPS, PITCH, Settings},
};
use std::{hint::black_box, time::Instant};

fn sample(adaptive: bool, covered: u32) -> (u32, u32, f64) {
    let cfg = Settings::default();
    let rates = [0, covered].map(|pct| FPS[cfg.effective_fps(pct, adaptive)]);
    let scenes = [SCENES[1], SCENES[4]];
    let mut grids = scenes.map(|_| Frame::for_grid(1920, 1080, PITCH[cfg.pitch]));
    for (scene, g) in scenes.iter().zip(&mut grids) {
        scene.render(g, 0.)
    }
    let start = Instant::now();
    // 120 ticks/second represent all supported frame periods exactly.
    for step in 1..=120 * 5 {
        for i in 0..2 {
            if step % (120 / rates[i]) == 0 {
                scenes[i].render(&mut grids[i], step as f32 / 120.);
                black_box(&grids[i]);
            }
        }
    }
    (rates[0], rates[1], start.elapsed().as_secs_f64() * 1000.)
}

fn main() {
    let mut results = [Vec::new(), Vec::new(), Vec::new()];
    for round in 0..7 {
        for j in 0..3 {
            let i = (round + j) % 3;
            let (a, b, ms) = sample(i != 0, [75, 50, 75][i]);
            results[i].push(ms);
            println!("round={} fps={a}+{b} time={ms:.2}ms", round + 1);
        }
    }
    for (i, mut group) in results.into_iter().enumerate() {
        group.sort_unstable_by(f64::total_cmp);
        println!("{} median={:.2}ms", ["fixed", "50%", "75%"][i], group[3]);
    }
}
