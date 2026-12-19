use glifo::{Frame, scenes::SCENES};
use std::{hint::black_box, io::Write, time::Instant};

fn main() -> std::io::Result<()> {
    let mut args = std::env::args().skip(1);
    let w = args.next().and_then(|v| v.parse().ok()).unwrap_or(1920);
    let h = args.next().and_then(|v| v.parse().ok()).unwrap_or(1080);
    let pitch = args.next().and_then(|v| v.parse().ok()).unwrap_or(6);
    let options: Vec<_> = args.collect();
    let export = options.iter().any(|s| s == "export");
    let verify = options.iter().any(|s| s == "verify");
    let gdi = options.iter().any(|s| s == "gdi");
    let grid = options.iter().any(|s| s == "grid");
    assert!(
        !grid || !(gdi || verify || export),
        "grid gera apenas células"
    );
    let mut frame = if grid {
        Frame::for_grid(w, h, pitch)
    } else if gdi || verify {
        Frame::for_desktop(w, h, pitch)
    } else {
        Frame::new(w, h, pitch)
    };
    #[cfg(windows)]
    let destination = gdi.then(|| offscreen::Target::new(w as i32, h as i32));
    #[cfg(not(windows))]
    assert!(!gdi, "GDI requer Windows");
    let mode = if grid {
        "CPU, apenas grade ASCII"
    } else if gdi {
        "CPU + GDI em memória"
    } else {
        "CPU, sem apresentação"
    };
    println!("{w} x {h} / {} px / {mode}", frame.pitch());
    for (i, scene) in SCENES.iter().enumerate() {
        if verify {
            // Compare full little-endian pixel streams between two builds, including
            // scene changes, fast motion, identical frames and returning to t = 0.
            let mut file = std::io::BufWriter::new(std::fs::File::create(format!(
                "target/check-{w}-{h}-{pitch}-{i}.bin"
            ))?);
            for t in [0., 1. / 48., 0.47, 0.47, 12.31, 0.] {
                scene.render(&mut frame, t);
                for px in frame.pixels() {
                    file.write_all(&px.to_le_bytes())?;
                }
            }
            file.flush()?;
            continue;
        }
        scene.render(&mut frame, 0.);
        #[cfg(windows)]
        if let Some(target) = &destination {
            target.copy(&mut frame);
        }
        let mut submitted = 0usize;
        let mut samples = [0.; 120];
        let mut draw = [0.; 120];
        let mut transfer = [0.; 120];
        for (j, sample) in samples.iter_mut().enumerate() {
            let now = Instant::now();
            scene.render(&mut frame, (j + 1) as f32 / 24.);
            let rendered = Instant::now();
            #[cfg(windows)]
            if let Some(target) = &destination {
                submitted += target.copy(&mut frame);
            }
            black_box(&frame);
            let done = Instant::now();
            draw[j] = (rendered - now).as_secs_f64() * 1000.;
            transfer[j] = (done - rendered).as_secs_f64() * 1000.;
            *sample = (done - now).as_secs_f64() * 1000.;
        }
        samples.sort_unstable_by(f64::total_cmp);
        draw.sort_unstable_by(f64::total_cmp);
        transfer.sort_unstable_by(f64::total_cmp);
        println!(
            "{:8}  mediana {:5.3} ms  p95 {:5.3} ms  desenho {:.3} ms  cópia {:.3} ms",
            scene.name(),
            samples[59],
            samples[113],
            draw[59],
            transfer[59]
        );
        if gdi {
            println!(
                "  pixels enviados: {:.1}%",
                100.0 * submitted as f64 / (w * h * samples.len()) as f64
            );
        }
        if export {
            let mut file =
                std::io::BufWriter::new(std::fs::File::create(format!("target/scene-{i}.ppm"))?);
            write!(file, "P6\n{w} {h}\n255\n")?;
            for px in frame.pixels() {
                file.write_all(&px.to_be_bytes()[1..])?;
            }
            file.flush()?;
        }
    }
    Ok(())
}

#[cfg(windows)]
mod offscreen {
    use std::ptr::null_mut;
    use windows_sys::Win32::Graphics::Gdi::*;

    pub struct Target {
        dc: HDC,
        bitmap: HBITMAP,
        old: HGDIOBJ,
    }

    impl Target {
        pub fn new(w: i32, h: i32) -> Self {
            unsafe {
                let dc = CreateCompatibleDC(null_mut());
                let bitmap = CreateBitmap(w, h, 1, 32, std::ptr::null());
                assert!(!dc.is_null() && !bitmap.is_null());
                let old = SelectObject(dc, bitmap);
                assert!(!old.is_null());
                Self { dc, bitmap, old }
            }
        }
        pub fn copy(&self, frame: &mut glifo::Frame) -> usize {
            unsafe {
                let area = glifo::desktop::present_dc(self.dc, frame, false).expect("falha GDI");
                assert_ne!(GdiFlush(), 0);
                area
            }
        }
    }
    impl Drop for Target {
        fn drop(&mut self) {
            unsafe {
                SelectObject(self.dc, self.old);
                DeleteObject(self.bitmap);
                DeleteDC(self.dc);
            }
        }
    }
}
