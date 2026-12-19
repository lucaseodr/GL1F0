//! Prepare an optional local Six Seven scene from the supplied nine-frame GIF.
//! cargo run --release -p glifo-create --example six_seven -- INPUT.gif OUTPUT_DIR
mod ascii_loop;

// Preserve the scarlet details even where a luminance-only ramp would
// leave just a few dots. The dither is anchored to the grid, never to time.
fn shade([r, g, b, a]: [u8; 4], index: usize, local: f32) -> u32 {
    let (r, g, b) = (r as f32, g as f32, b as f32);
    let light = 0.24 * r + 0.64 * g + 0.12 * b;
    let scarlet = (r - g.max(b) * 1.39 - 8.).max(0.);
    // Restore thin ink strokes lost when reducing to the ASCII grid.
    let edge = (light - local).clamp(-36., 20.);
    let v = ((light - 12. + scarlet * 0.46 + edge * 0.88) / 207.).clamp(0., 1.);
    if a < 64 || light < 14. || v < 0.015 {
        return 0x20000000;
    }
    let mut seed = (index as u32).wrapping_mul(0x9e3779b9);
    seed = (seed ^ (seed >> 16)).wrapping_mul(0x85ebca6b);
    let noise = (seed >> 24) as f32 / 255. - 0.5;
    let ramp = b".:-+*xoOX018AWM%#@@";
    let tone = v.powf(0.62);
    let rank = (tone * (ramp.len() - 1) as f32 + noise * 2.5)
        .round()
        .clamp(0., (ramp.len() - 1) as f32) as usize;
    let base = (32. + 226. * tone) / light.max(1.);
    let red = (scarlet / 34.).min(1.);
    let tint = |n: f32| (n * base * a as f32 / 255.) as u8;
    let rgb = [
        tint(r + scarlet),
        tint(g * (1.06 - 0.50 * red)),
        tint(b * (1.12 - 0.48 * red)),
    ];
    u32::from_be_bytes([ramp[rank], rgb[0], rgb[1], rgb[2]])
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    ascii_loop::export(ascii_loop::SceneProfile {
        name: "Six Seven",
        width: 320,
        height: 120,
        frames: 9,
        delay_ms: 140,
        cover: 7,
        shade,
    })
}
