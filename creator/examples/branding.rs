//! Render installation artwork with the same pixel mark and ASCII renderer as Studio.
#[path = "../../src/brand.rs"]
mod brand;
use glifo::{Frame, scenes::Scene};
use image::{Rgb, RgbImage};
use std::path::PathBuf;

const AMBER: Rgb<u8> = Rgb([255, 137, 85]);
fn stamp(img: &mut RgbImage, x: u32, y: u32, scale: u32, mask: &[u16], width: u32, color: Rgb<u8>) {
    for (i, row) in mask.iter().enumerate() {
        for j in 0..width {
            if (row >> (width - 1 - j)) & 1 != 0 {
                for v in 0..scale {
                    for u in 0..scale {
                        img.put_pixel(x + j * scale + u, y + i as u32 * scale + v, color);
                    }
                }
            }
        }
    }
}
fn title(img: &mut RgbImage, x: u32, y: u32, k: u32) {
    let letters = [
        [14, 17, 16, 23, 17, 17, 14],
        [16, 16, 16, 16, 16, 16, 31],
        [4, 12, 4, 4, 4, 4, 14],
        [31, 16, 16, 30, 16, 16, 16],
        [14, 17, 19, 21, 25, 17, 14],
    ];
    for (i, mask) in letters.iter().enumerate() {
        stamp(
            img,
            x + i as u32 * 7 * k,
            y,
            k,
            mask,
            5,
            Rgb([255, 244, 235]),
        );
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = PathBuf::from(std::env::args_os().nth(1).unwrap());
    std::fs::create_dir_all(&out)?;
    let mut logo = RgbImage::from_pixel(165, 165, Rgb([24, 23, 27]));
    stamp(&mut logo, 33, 33, 11, &brand::LOGO, 9, AMBER);
    logo.save(out.join("logo.png"))?;
    for (name, w, h) in [("sidebar", 492u32, 942u32), ("banner", 1440, 430)] {
        let mut art = RgbImage::new(w, h);
        let side = w < h;
        let mut frame = if side {
            Frame::new(840, 960, 4)
        } else {
            Frame::new(1440, 590, 4)
        };
        Scene::Orbit.render(&mut frame, 2.);
        for (x, y, px) in art.enumerate_pixels_mut() {
            let u = if side { x as i32 + 165 } else { x as i32 - 395 };
            let v = if side { y as i32 - 108 } else { y as i32 + 80 };
            let rgb = if u >= 0 && v >= 0 {
                frame.pixels()[u as usize + v as usize * frame.width]
            } else {
                glifo::BLACK
            };
            let [_, r, g, b] = rgb.to_be_bytes();
            let k = if side {
                (y as f32 / 340.).clamp(0.1, 1.)
            } else {
                ((x as f32 - 652.) / 225.).clamp(0.08, 1.)
            };
            *px = Rgb([
                14u8.saturating_add((r as f32 * k * 1.7) as u8),
                15u8.saturating_add((g as f32 * k * 1.6) as u8),
                21u8.saturating_add((b as f32 * k * 1.55) as u8),
            ]);
        }
        if side {
            stamp(&mut art, 45, 68, 8, &brand::LOGO, 9, AMBER);
            title(&mut art, 143, 76, 9);
        } else {
            stamp(&mut art, 76, 151, 14, &brand::LOGO, 9, AMBER);
            title(&mut art, 236, 165, 14);
        }
        art.save(out.join(format!("{name}.png")))?;
    }
    Ok(())
}
