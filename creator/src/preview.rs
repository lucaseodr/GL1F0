use super::{Clip, Result};
use std::{borrow::Cow, fs::File, io::BufWriter, path::Path};

// Fixed palette and a single reusable raster. GIF quantization affects only this export.
pub fn export(clip: &Clip, path: &Path) -> Result<()> {
    let mut frame = glifo::Frame::new(1152, 648, 6);
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("png"))
    {
        clip.render(&mut frame, 0);
        let img = image::RgbImage::from_fn(1152, 648, |x, y| {
            let [_, r, g, b] = frame.pixels()[(y * 1152 + x) as usize].to_be_bytes();
            image::Rgb([r, g, b])
        });
        img.write_to(
            &mut BufWriter::new(File::create_new(path)?),
            image::ImageFormat::Png,
        )?;
        return Ok(());
    }
    let mut palette = Vec::new();
    for i in 0..256 {
        palette.extend(
            [
                (i >> 5) * 255 / 7,
                ((i >> 2) & 7) * 255 / 7,
                (i & 3) * 255 / 3,
            ]
            .map(|v| v as u8),
        );
    }
    palette[..3].copy_from_slice(&[3, 5, 10]);
    let mut out = gif::Encoder::new(BufWriter::new(File::create_new(path)?), 1152, 648, &palette)?;
    out.set_repeat(gif::Repeat::Infinite)?;
    let mut bitmap = vec![0u8; 1152 * 648];
    for i in 0..clip.count() {
        clip.render(&mut frame, i);
        for (v, p) in bitmap.iter_mut().zip(frame.pixels()) {
            let [_, r, g, b] = p.to_be_bytes();
            *v = (r & 224) | ((g >> 3) & 28) | (b >> 6);
        }
        out.write_frame(&gif::Frame {
            width: 1152,
            height: 648,
            delay: clip.delay(i).div_ceil(10) as u16,
            buffer: Cow::Borrowed(&bitmap),
            ..Default::default()
        })?;
    }
    out.into_inner()?;
    Ok(())
}
