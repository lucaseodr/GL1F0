use super::*;

pub(super) struct Particle {
    angle: f32,
    radius: f32,
    scatter: f32,
}
pub(super) fn render(f: &mut Frame, t: f32, stars: &mut Vec<Particle>) {
    let init = stars.is_empty();
    if init {
        stars.reserve(f.cell_count());
    }
    f.draw(|x, y, i| {
        let s = hash(i);
        if init {
            let u = x * 0.92 - y * 0.39;
            let v = (x * 0.39 + y * 0.92) * 1.78;
            let r = (u * u + v * v).sqrt();
            stars.push(Particle {
                angle: v.atan2(u) * 3. + (r + 0.17).ln() * 10.5,
                radius: r,
                scatter: (x * 14. + (y * 18.).cos()).sin() * 0.43 + noise(s) * 0.65,
            });
        }
        let p = &stars[i as usize];
        let r = p.radius;
        if r > 1.62 {
            return sky(t, s);
        }
        let a = p.angle - t * 0.46 + p.scatter;
        let arm = 0.5 + 0.5 * a.cos();
        let dust = 0.5 + 0.5 * (a * 2. + p.scatter * 4. + t * 0.25).sin();
        let halo = 1. / (1. + r * r * 15.);
        let cloud = unit(1.56 - r) * (arm * 0.85 + 0.15) * (0.18 + dust * 0.37 + noise(s) * 0.57);
        let flux = halo * 1.22 + cloud;
        if flux < 0.12 {
            return sky(t, s);
        }
        if s % 37 < 2 && cloud > 0.13 {
            return Cell::new(b'+', mix(0x82afff, 0xfffbd3, cloud));
        }
        let edge = mix(0x3021c2, 0x47eaff, arm * dust);
        let core = mix(0xff4096, 0xfff4b2, halo * 1.85);
        ink(mix(edge, core, halo * 2.1 + dust * 0.23), flux, s)
    })
}
