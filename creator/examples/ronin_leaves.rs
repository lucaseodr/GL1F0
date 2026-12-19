//! ronin_leaves DIR ORIGINAL.glifo extracts the pose into DIR/Scenes.
//! Run a copy of the example inside DIR without arguments for the preview.
use glifo::{Frame, clip::Clip, scenes::Scene};
use std::{
    fs::{self, File},
    io::BufWriter,
    path::PathBuf,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if let [dir, input] = args.as_slice() {
        let clip = Clip::load(&PathBuf::from(input))?;
        if clip.size() != (272, 120) || clip.count() != 16 || clip.duration() != 1600 {
            return Err("Expected the original Ronin loop".into());
        }
        let mut cells = clip.words(10).unwrap().to_vec();
        // Isolated leaves printed on the sky in this pose would otherwise
        // stay frozen next to the animated ones. Exclude hair and scarf.
        for (x1, x2, y1, y2) in [
            (32, 46, 0, 13),
            (12, 22, 23, 31),
            (50, 78, 17, 30),
            (21, 42, 76, 86),
        ] {
            for y in y1..y2 {
                cells[y * 272 + x1..y * 272 + x2].fill(0x20000000);
            }
        }
        let mut pose = Clip::new(272, 120)?;
        pose.push(1000, &cells)?;
        let scenes = PathBuf::from(dir).join("Scenes");
        fs::create_dir_all(&scenes)?;
        pose.save(&scenes.join("Ronin.glifo"))?;
        return Ok(());
    }
    if !args.is_empty() || Scene::Ronin.local_clip().is_none_or(|c| c.count() != 1) {
        return Err("Expected DIR ORIGINAL.glifo or a single pose beside the example".into());
    }
    let root = std::env::current_exe()?.parent().unwrap().to_owned();
    let mut still = Frame::new(1920, 1080, 6);
    Scene::Ronin.render(&mut still, 2.);
    let pixels: Vec<_> = still
        .pixels()
        .iter()
        .flat_map(|p| {
            let [_, r, g, b] = p.to_be_bytes();
            [r, g, b]
        })
        .collect();
    image::save_buffer(
        root.join("Ronin.png"),
        &pixels,
        1920,
        1080,
        image::ExtendedColorType::Rgb8,
    )?;

    let mut frame = Frame::new(960, 540, 3);
    let file = BufWriter::new(File::create_new(root.join("Ronin.gif"))?);
    let mut enc = gif::Encoder::new(file, 960, 540, &[])?;
    enc.set_repeat(gif::Repeat::Infinite)?;
    let mut previous = vec![u32::MAX; 960 * 540];
    let mut delta = vec![0; 960 * 540 * 4];
    for n in 0..(16 * 20) {
        Scene::Ronin.render(&mut frame, n as f32 / 20.);
        for ((px, old), &new) in delta
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(&mut previous)
            .zip(frame.pixels())
        {
            if new == *old {
                px.fill(0);
            } else {
                let [_, r, g, b] = new.to_be_bytes();
                px.copy_from_slice(&[r, g, b, 255]);
                *old = new;
            }
        }
        let mut f = gif::Frame::from_rgba_speed(960, 540, &mut delta, 10);
        f.delay = 5;
        f.dispose = gif::DisposalMethod::Keep;
        enc.write_frame(&f)?;
    }
    Ok(())
}
