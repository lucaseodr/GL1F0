//! Repeatable packed-cell workload without desktop hooks, telemetry or audio input.
use glifo::{
    Frame,
    interaction::{Input, Reactor, Readings},
    painter::Painter,
    scenes::Scene,
    settings::{Interaction, Settings},
};
use std::{hint::black_box, time::Instant};

fn run(mode: usize) -> f64 {
    let scenes = [Scene::Iris, Scene::Aurora];
    let mut frames = scenes.map(|_| Frame::for_grid(1920, 1080, 6));
    let mut painters = scenes.map(|_| Painter::default());
    let mut effects = scenes.map(|_| Reactor::default());
    let cfg = Settings {
        interaction: Interaction {
            light: mode >= 2,
            ripple: mode >= 2,
            parallax: mode >= 2,
            clock: mode >= 1,
            cpu: mode >= 1,
            ram: mode >= 1,
            gpu: mode >= 1,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut render = |k: usize| {
        let t = k as f32 / 24.;
        let point = (t.sin() * 0.4 + 0.5, t.cos() * 0.35 + 0.5);
        let audio =
            (mode == 3).then(|| std::array::from_fn(|i| 0.49 + 0.45 * (i as f32 + t * 2.).cos()));
        for i in 0..2 {
            let cursor = (mode >= 2 && i == (k / 60) % 2).then_some(point);
            let input = Input {
                elapsed: 1. / 24.,
                cursor,
                click: cursor.filter(|_| k.is_multiple_of(12)),
                spectrum: audio,
                readings: Readings {
                    hour: 19,
                    minute: 42,
                    cpu: Some(10),
                    ram: Some(53),
                    gpu: Some(14),
                },
            };
            effects[i].draw(
                &mut painters[i],
                &mut frames[i],
                black_box(cfg),
                input,
                |f| scenes[i].render(f, t),
            );
            black_box(&frames[i]);
        }
    };
    render(0);
    let start = Instant::now();
    for k in 1..=120 {
        render(k)
    }
    start.elapsed().as_secs_f64() * 1000. / 120.
}
fn main() {
    let mut results = [(); 4].map(|_| Vec::new());
    for round in 0..7 {
        for j in 0..4 {
            let mode = (round + j) % 4;
            results[mode].push(run(mode));
        }
    }
    for (name, mut group) in ["disabled", "meters", "meters + pointer", "all"]
        .into_iter()
        .zip(results)
    {
        group.sort_unstable_by(f64::total_cmp);
        println!("{name}: {:.3} ms/pair {group:.3?}", group[3])
    }
}
