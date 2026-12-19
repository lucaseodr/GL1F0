use super::*;

pub(super) struct Ray {
    depth: f32,
    angle: f32,
    edge: f32,
    trace: f32,
    fade: f32,
}
pub(super) fn render(f: &mut Frame, t: f32, rays: &mut Vec<Ray>) {
    let init = rays.is_empty();
    if init {
        rays.reserve(f.cell_count())
    }
    let advance = (t * 1.39).rem_euclid(3.);
    f.draw(|x, y, i| {
        if init {
            let r = (x * x + y * y).sqrt();
            let a = y.atan2(x);
            // Intersect a ray with the six faces of a tunnel.
            let d = x.abs().max(x.abs() * 0.5 + y.abs() * 0.866).max(0.001);
            let depth = -(d * 0.8).ln() * 3.2;
            let angular = a * 3. / std::f32::consts::PI;
            let side = angular.rem_euclid(1.) - 0.5;
            let lane = (angular * 4.).rem_euclid(1.) - 0.5;
            rays.push(Ray {
                depth: depth.rem_euclid(3.),
                angle: depth * 0.7 + a * 3.,
                edge: 0.94 / (1. + side * side * 7200.),
                trace: 0.4 / (1. + lane * lane * 560.),
                fade: unit((r - 0.052) * 2.5),
            });
        }
        let ray = &rays[i as usize];
        let s = hash(i);
        let z = ray.depth + advance;
        let ring = z.fract() - 0.5;
        let b = 1. / (1. + ring * ring * 630.);
        let trace = if (if z >= 3. { z - 3. } else { z }) < 1.1 {
            ray.trace
        } else {
            0.
        };
        let energy = (b + ray.edge + trace) * ray.fade;
        if energy < 0.057 {
            sky(t, s)
        } else {
            let hue = (ray.angle - t * 1.027).sin();
            let color = mix(0x6c2aff, 0x03eaff, 0.48 + 0.51 * hue);
            ink(mix(color, 0xe1faff, energy - 0.76), energy, s)
        }
    })
}
