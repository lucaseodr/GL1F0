//! Compare the same switches with and without a packed-cell transition.
use glifo::{
    Frame,
    interaction::{Input, Reactor},
    painter::Painter,
    playlist::Transition,
    scenes::Scene,
    settings::Settings,
};
use std::{hint::black_box, time::Instant};

fn run(style: Transition) -> (f64, f64) {
    let scenes = [Scene::Iris, Scene::Aurora];
    let mut frames = scenes.map(|_| Frame::for_grid(1920, 1080, 6));
    let mut painters = scenes.map(|_| Painter::default());
    let mut effects = scenes.map(|_| Reactor::default());
    let mut render = |k: usize, swap: bool| {
        for i in 0..2 {
            if swap && k == 0 {
                effects[i] = Reactor::default();
                effects[i].transition(&frames[i], style);
            }
            effects[i].draw(
                &mut painters[i],
                &mut frames[i],
                black_box(Settings::default()),
                Input {
                    elapsed: 1. / 24.,
                    ..Default::default()
                },
                |f| scenes[i ^ usize::from(swap)].render(f, k as f32 / 24.),
            );
            black_box(&frames[i]);
        }
    };
    for i in 0..10 {
        render(i, false);
    }
    let start = Instant::now();
    for i in 0..15 {
        render(i, true);
    }
    let during = start.elapsed().as_secs_f64() * 1000. / 15.;
    for i in 15..360 {
        render(i, true);
    }
    (during, start.elapsed().as_secs_f64() * 1000. / 360.)
}
fn main() {
    let mut results = [(); 3].map(|_| (Vec::new(), Vec::new()));
    let styles = [Transition::Cut, Transition::Dissolve, Transition::Wipe];
    for round in 0..7 {
        for j in 0..3 {
            let i = (round + j) % 3;
            let (during, total) = run(styles[i]);
            results[i].0.push(during);
            results[i].1.push(total);
        }
    }
    for (style, (mut during, mut total)) in styles.into_iter().zip(results) {
        during.sort_unstable_by(f64::total_cmp);
        total.sort_unstable_by(f64::total_cmp);
        println!("{style:?} ms/pair over 15 frames {during:.3?}, over 360 {total:.3?}");
    }
}
