//! cargo run --release -p glifo-create --example ronin -- INPUT.gif OUTPUT_DIR
mod ascii_loop;

// Lift the dark lacquer and skin independently of the red energy. The same
// curve and screen-space grain apply to every frame, including the flash.
fn shade([r, g, b, a]: [u8; 4], index: usize, local: f32) -> u32 {
    let (r, g, b) = (r as f32, g as f32, b as f32);
    let light = 0.24 * r + 0.64 * g + 0.12 * b;
    let red = (r - 1.48 * g.max(b) - 6.).max(0.);
    let detail = (light - local).clamp(-13., 18.);
    let v = (light - 4. + red * 0.33 + detail * 0.95).max(0.);
    if a < 64 || v < 1.5 {
        return 0x20000000;
    }
    // Keep small red highlights (especially the eye) above the dark hair.
    let glint = (red / 62.).min(1.) * (detail / 10.).clamp(0., 1.);
    let tone = (v / (v + 56.) * 1.26 + glint * 0.14).min(1.);
    let ramp = b".:-+*xoOX018AWM%#@@";
    let hash = (index as u32).wrapping_mul(0x9e3779b9);
    let grain = ((hash ^ (hash >> 13)).wrapping_mul(0x85ebca6b) >> 24) as f32 / 255. - 0.5;
    let rank = (tone * (ramp.len() - 1) as f32 + grain * 2.4)
        .round()
        .clamp(0., (ramp.len() - 1) as f32) as usize;
    let strength = (36. + tone * 225.) / light.max(1.) * a as f32 / 255.;
    let scarlet = (red / 45.).min(1.);
    let rgb = [
        (r * strength).min(64. + 275. * tone) as u8,
        (g * strength * (1.06 - 0.52 * scarlet)) as u8,
        (b * strength * (1.14 - 0.49 * scarlet)) as u8,
    ];
    u32::from_be_bytes([ramp[rank], rgb[0], rgb[1], rgb[2]])
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    ascii_loop::export(ascii_loop::SceneProfile {
        name: "Ronin",
        width: 272,
        height: 120,
        frames: 16,
        delay_ms: 100,
        cover: 10,
        shade,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shadows_and_red_highlights_stay_distinct() {
        assert_eq!(shade([0, 0, 0, 255], 3, 0.), 0x20000000);
        assert_eq!(shade([255, 0, 0, 0], 3, 0.), 0x20000000);
        let cloth = shade([58, 6, 12, 255], 3, 19.);
        let eye = shade([160, 8, 15, 255], 3, 12.);
        assert_ne!(cloth >> 24, u32::from(b' '));
        assert!((eye & 0xff0000) > (cloth & 0xff0000));
        assert_ne!(eye >> 24, cloth >> 24);
    }
}
