//! Offscreen cost of two 1080p grids compared with a split panoramic frame.
use glifo::{
    Frame,
    interaction::{Input, Reactor},
    painter::Painter,
    scenes::Scene,
    settings::Settings,
};
use std::{hint::black_box, time::Instant};

fn run(mode: usize) -> f64 {
    let mut targets = [(); 2].map(|_| Frame::for_grid(1920, 1080, 6));
    let mut wide = Frame::for_grid(3840, 1080, 6);
    let mut fx = Reactor::default();
    let mut painter = Painter::default();
    let mut cfg = Settings::default();
    cfg.interaction.particles = mode == 2;
    let mut step = |k: usize| {
        let t = k as f32 / 24.;
        if mode == 0 {
            for f in &mut targets {
                Scene::Tokyo.render(f, t);
            }
        } else {
            fx.draw(
                &mut painter,
                &mut wide,
                black_box(cfg),
                Input {
                    elapsed: 1. / 24.,
                    ..Default::default()
                },
                |f| Scene::Tokyo.render(f, t),
            );
            for (i, out) in targets.iter_mut().enumerate() {
                wide.copy_region(out, (1920 * i, 0));
            }
        }
        black_box(&targets);
    };
    for k in 0..10 {
        step(k);
    }
    let start = Instant::now();
    for k in 10..130 {
        step(k);
    }
    start.elapsed().as_secs_f64() * 1000. / 120.
}
fn main() {
    let mut samples = [(); 3].map(|_| Vec::new());
    for round in 0..7 {
        for j in 0..3 {
            let m = (j + round) % 3;
            samples[m].push(run(m));
        }
    }
    for (name, mut group) in ["independent", "panorama", "with particles"]
        .into_iter()
        .zip(samples)
    {
        group.sort_unstable_by(f64::total_cmp);
        println!("{name} ms/pair {group:.3?}");
    }
}
