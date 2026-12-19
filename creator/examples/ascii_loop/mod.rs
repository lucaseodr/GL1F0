use glifo::{Frame, clip::Clip};
use image::{AnimationDecoder, codecs::gif::GifDecoder, imageops};
use std::{
    fs::{self, File},
    io::{BufReader, BufWriter},
    path::Path,
};

pub struct SceneProfile {
    pub name: &'static str,
    pub width: usize,
    pub height: usize,
    pub frames: usize,
    pub delay_ms: u32,
    pub cover: usize,
    pub shade: fn([u8; 4], usize, f32) -> u32,
}
fn convert(path: &Path, profile: &SceneProfile) -> Result<Clip, Box<dyn std::error::Error>> {
    let mut decoder = GifDecoder::new(BufReader::new(File::open(path)?))?;
    use image::ImageDecoder;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(2048);
    limits.max_image_height = Some(2048);
    decoder.set_limits(limits)?;
    let mut clip = Clip::new(profile.width, profile.height)?;
    for item in decoder.into_frames() {
        let frame = item?;
        let (num, den) = frame.delay().numer_denom_ms();
        if u64::from(num) != u64::from(profile.delay_ms) * u64::from(den)
            || clip.count() >= profile.frames
        {
            return Err("Unexpected GIF timing or frame count for this scene".into());
        }
        let grid = imageops::resize(
            frame.buffer(),
            profile.width as u32,
            profile.height as u32,
            imageops::FilterType::Lanczos3,
        );
        let blurred = imageops::blur(&grid, 1.4);
        let words: Vec<_> = grid
            .pixels()
            .zip(blurred.pixels())
            .enumerate()
            .map(|(i, (p, q))| {
                (profile.shade)(
                    p.0,
                    i,
                    0.24 * q[0] as f32 + 0.64 * q[1] as f32 + 0.12 * q[2] as f32,
                )
            })
            .collect();
        clip.push(profile.delay_ms, &words)?;
    }
    if clip.count() != profile.frames {
        return Err("Incomplete animation".into());
    }
    Ok(clip)
}

fn pixels(frame: &Frame) -> Vec<u8> {
    frame
        .pixels()
        .iter()
        .flat_map(|p| {
            let [_, r, g, b] = p.to_be_bytes();
            [r, g, b]
        })
        .collect()
}

pub fn export(profile: SceneProfile) -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [input, directory] = args.as_slice() else {
        return Err("Expected INPUT.gif OUTPUT_DIR".into());
    };
    let root = Path::new(directory);
    let clip = convert(Path::new(input), &profile)?;
    fs::create_dir_all(root.join("Scenes"))?;
    let path = root.join("Scenes").join(format!("{}.glifo", profile.name));
    let stem = profile.name.replace(' ', "-");
    clip.save(&path)?;
    let clip = Clip::load(&path)?;
    let mut still = Frame::new(1920, 1080, 6);
    clip.render(&mut still, profile.cover);
    image::save_buffer(
        root.join(format!("{stem}.png")),
        &pixels(&still),
        1920,
        1080,
        image::ExtendedColorType::Rgb8,
    )?;
    let mut frame = Frame::new(960, 540, 3);
    let file = BufWriter::new(File::create_new(root.join(format!("{stem}.gif")))?);
    let mut encoder = gif::Encoder::new(file, 960, 540, &[])?;
    encoder.set_repeat(gif::Repeat::Infinite)?;
    for i in 0..clip.count() {
        clip.render(&mut frame, i);
        let rgb = pixels(&frame);
        if i == 0 || i == profile.cover {
            image::save_buffer(
                root.join(format!("pose-{i}.png")),
                &rgb,
                960,
                540,
                image::ExtendedColorType::Rgb8,
            )?;
        }
        let mut f = gif::Frame::from_rgb_speed(960, 540, &rgb, 10);
        f.delay = (clip.delay(i) / 10) as u16;
        encoder.write_frame(&f)?;
    }
    Ok(())
}
