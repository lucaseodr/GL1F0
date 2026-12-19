//! Decode once, outside the wallpaper process.
use glifo::i18n::t;
mod ai;
mod preview;
mod style;
#[cfg(windows)]
mod video;

use glifo::clip::{Clip, MAX_FRAMES};
use image::{
    AnimationDecoder, ImageDecoder, ImageFormat, ImageReader, Limits, RgbaImage, imageops,
};
use std::{env, fs::File, io::BufReader, path::Path};
use style::Style;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Default)]
struct Source {
    frames: Vec<(RgbaImage, u32)>,
}

impl Source {
    fn add(&mut self, img: RgbaImage, ms: u32) -> Result<()> {
        if self.frames.len() >= MAX_FRAMES {
            return Err(t::too_many_frames().into());
        }
        let (w, h) = img.dimensions();
        if w == 0 || h == 0 {
            return Err(t::empty_image().into());
        }
        // At 6×9 a character is taller than it is wide. Fit without stretching.
        let ratio = 1.5 * w as f64 / h as f64;
        let (cols, rows) = (
            (120. * ratio).round().clamp(1., 320.) as u32,
            (320. / ratio).round().clamp(1., 120.) as u32,
        );
        let small = imageops::resize(&img, cols, rows, imageops::FilterType::Triangle);
        self.frames.push((small, ms));
        Ok(())
    }
    fn animated(&mut self, frames: image::Frames<'_>) -> Result<()> {
        for item in frames {
            let f = item?;
            let (num, den) = f.delay().numer_denom_ms();
            let ms = if num == 0 {
                100
            } else {
                (num as f64 / den as f64).round().clamp(1., 60000.) as u32
            };
            self.add(f.into_buffer(), ms)?;
        }
        Ok(())
    }

    fn read(path: &Path) -> Result<Self> {
        // MFCreateSourceReaderFromURL expects a DOS path, not a verbatim UNC prefix.
        let full = std::path::absolute(path)?;
        if !full.is_file() {
            return Err(t::local_file().into());
        }
        #[cfg(windows)]
        if matches!(
            full.extension()
                .and_then(|v| v.to_str())
                .unwrap_or("")
                .to_ascii_lowercase()
                .as_str(),
            "mp4" | "mov" | "m4v" | "avi" | "wmv" | "webm"
        ) {
            return video::read(&full);
        }
        let mut source = Self::default();
        let mut input = ImageReader::open(&full)?.with_guessed_format()?;
        let mut limits = Limits::default();
        limits.max_image_width = Some(8192);
        limits.max_image_height = Some(8192);
        limits.max_alloc = Some(192 * 1024 * 1024);
        input.limits(limits.clone());
        match input.format() {
            Some(ImageFormat::Gif) => {
                let mut gif =
                    image::codecs::gif::GifDecoder::new(BufReader::new(File::open(full)?))?;
                gif.set_limits(limits)?;
                source.animated(gif.into_frames())?;
            }
            Some(ImageFormat::WebP) => {
                let mut webp =
                    image::codecs::webp::WebPDecoder::new(BufReader::new(File::open(full)?))?;
                webp.set_limits(limits)?;
                if webp.has_animation() {
                    source.animated(webp.into_frames())?;
                } else {
                    source.add(input.decode()?.into_rgba8(), 1000)?;
                }
            }
            Some(ImageFormat::Png) => {
                let png = image::codecs::png::PngDecoder::with_limits(
                    BufReader::new(File::open(full)?),
                    limits,
                )?;
                if png.is_apng()? {
                    source.animated(png.apng()?.into_frames())?;
                } else {
                    source.add(input.decode()?.into_rgba8(), 1000)?;
                }
            }
            _ => source.add(input.decode()?.into_rgba8(), 1000)?,
        }
        Ok(source)
    }
}

fn run() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if args.len() == 3 && args[0] == "--preview" {
        return preview::export(&Clip::load(Path::new(&args[1]))?, Path::new(&args[2]));
    }
    if args.len() == 1 && args[0] == "--prompt" {
        println!("{}", include_str!("../prompt.txt"));
        return Ok(());
    }
    if !(2..=4).contains(&args.len()) {
        return Err(format!("{}: glifo-create INPUT|- OUTPUT.glifo [STYLE.json | --ai PROMPT | --vision PROMPT]\n       glifo-create --preview FILE.glifo OUTPUT.gif\n       glifo-create --prompt",t::usage()).into());
    }
    let source = if args[0] == "-" {
        Source::default()
    } else {
        Source::read(Path::new(&args[0]))?
    };
    let mut remote = false;
    let style = match &args[2..] {
        [] => Style::default(),
        [path] => {
            if std::fs::metadata(path)?.len() > 256 * 1024 {
                return Err(t::large_recipe().into());
            }
            ai::parse(&std::fs::read_to_string(path)?)?
        }
        [flag, prompt] if flag == "--ai" || flag == "--vision" => {
            remote = true;
            let mode = if source.frames.is_empty() {
                "Crie arte sem mídia usando art."
            } else {
                "Estilize mídia local sem usar art."
            };
            ai::request(
                &source,
                &format!("{mode} {}", prompt.to_string_lossy()),
                flag == "--vision",
            )?
        }
        _ => return Err(t::invalid_options().into()),
    };
    let clip = style.bake(&source)?;
    if remote {
        let recipe = Path::new(&args[1]).with_extension("json");
        serde_json::to_writer_pretty(File::create_new(recipe)?, &style)?;
    }
    clip.save(Path::new(&args[1]))?;
    println!(
        "{} × {} · {} {} · {} ms",
        clip.size().0,
        clip.size().1,
        clip.count(),
        t::frames(),
        clip.duration()
    );
    Ok(())
}
fn main() {
    use glifo::i18n::Language;
    match env::var("GLIFO_LANGUAGE").as_deref() {
        Ok("pt-BR") => Language::Portuguese,
        Ok("en") => Language::English,
        Ok("es") => Language::Spanish,
        _ => Language::Auto,
    }
    .apply();
    if let Err(err) = run() {
        eprintln!("{err}");
        std::process::exit(1);
    }
}
