#![cfg(feature = "mcp")]
use glifo::{Frame, scenes::SCENES};
use std::{fs::File, io::BufWriter};

#[test]
fn export_new_scenes_and_check_distinct_frames() {
    const W: usize = 640;
    const H: usize = 360;
    const SPACE: usize = 10;
    let width = 2 * W + SPACE;
    let scenes = &SCENES[5..];
    let height = scenes.len().div_ceil(2) * (H + SPACE) - SPACE;
    let mut sheet = vec![0u8; width * height * 3];
    let mut fingerprints = std::collections::HashSet::new();
    for (index, scene) in scenes.iter().enumerate() {
        let mut f = Frame::new(W, H, 3);
        scene.render(&mut f, 2.);
        let mut signature = 0_u64;
        for (row, line) in f.pixels().as_chunks::<W>().0.iter().enumerate() {
            let y = (index / 2) * (H + SPACE) + row;
            let x = (index % 2) * (W + SPACE);
            let start = (y * width + x) * 3;
            for (out, pixel) in sheet[start..start + 3 * W]
                .as_chunks_mut::<3>()
                .0
                .iter_mut()
                .zip(line)
            {
                out.copy_from_slice(&pixel.to_be_bytes()[1..]);
                signature = signature.rotate_left(7) ^ u64::from(*pixel);
            }
        }
        assert!(fingerprints.insert(signature), "duplicate {}", scene.name());
    }
    assert_eq!(fingerprints.len(), scenes.len());
    let file = BufWriter::new(File::create("target/collection.png").unwrap());
    let mut png = png::Encoder::new(file, width as u32, height as u32);
    png.set_color(png::ColorType::Rgb);
    png.write_header()
        .unwrap()
        .write_image_data(&sheet)
        .unwrap();
}
