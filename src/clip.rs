//! Portable ASCII loops. No paths, codecs, scripts or network access at playback.
use crate::i18n::t;
use crate::{Cell, Frame};
use std::{
    fs::File,
    io::{self, Read, Write},
    path::Path,
};

const MAGIC: &[u8] = b"GLIFO\x01";
pub const MAX_BYTES: usize = 64 * 1024 * 1024;
pub const MAX_FRAMES: usize = 600;
pub const GLYPHS: &[u8] = b" .:-=+*~/|xoO018XAWM%#@";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Fit {
    #[default]
    Contain,
    Cover,
    Stretch,
}
impl Fit {
    pub const ALL: [Self; 3] = [Self::Contain, Self::Cover, Self::Stretch];
}

#[derive(Debug)]
pub struct Clip {
    cols: usize,
    rows: usize,
    ends: Vec<u32>,
    // Each word holds one ASCII byte and 24 bits of RGB, identical to the GPU layout.
    cells: Vec<u32>,
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, t::invalid_clip())
}

impl Clip {
    pub fn new(cols: usize, rows: usize) -> io::Result<Self> {
        if !(1..=640).contains(&cols) || !(1..=360).contains(&rows) {
            return Err(invalid());
        }
        Ok(Self {
            cols,
            rows,
            ends: Vec::new(),
            cells: Vec::new(),
        })
    }
    pub fn size(&self) -> (usize, usize) {
        (self.cols, self.rows)
    }
    pub fn count(&self) -> usize {
        self.ends.len()
    }
    pub fn duration(&self) -> u32 {
        self.ends.last().copied().unwrap_or(0)
    }
    pub fn delay(&self, i: usize) -> u32 {
        self.ends[i] - if i == 0 { 0 } else { self.ends[i - 1] }
    }
    pub fn push(&mut self, delay_ms: u32, cells: &[u32]) -> io::Result<()> {
        if self.count() >= MAX_FRAMES
            || !(1..=60000).contains(&delay_ms)
            || cells.len() != self.cols * self.rows
            || (self.cells.len() + cells.len()) * 4 > MAX_BYTES
            || cells.iter().any(|&w| !GLYPHS.contains(&((w >> 24) as u8)))
        {
            return Err(invalid());
        }
        self.ends.push(self.duration() + delay_ms);
        self.cells.extend_from_slice(cells);
        Ok(())
    }
    pub fn save(&self, path: &Path) -> io::Result<()> {
        if self.count() == 0 {
            return Err(invalid());
        }
        let mut out = io::BufWriter::new(File::create_new(path)?);
        out.write_all(MAGIC)?;
        for n in [self.cols, self.rows, self.count()] {
            out.write_all(&(n as u16).to_le_bytes())?;
        }
        for (i, frame) in self.cells.chunks_exact(self.cols * self.rows).enumerate() {
            out.write_all(&(self.delay(i) as u16).to_le_bytes())?;
            for word in frame {
                out.write_all(&word.to_le_bytes())?;
            }
        }
        out.flush()
    }
    pub fn load(path: &Path) -> io::Result<Self> {
        Self::read(path, false)
    }

    /// Decode just one frame for the library, even if the loop is 64 MiB.
    pub fn poster(path: &Path) -> io::Result<Self> {
        Self::read(path, true)
    }
    fn read(path: &Path, poster: bool) -> io::Result<Self> {
        let file = File::open(path)?;
        let bytes = file.metadata()?.len();
        Self::decode(file, bytes, poster)
    }

    pub(crate) fn embedded(data: &'static [u8]) -> Self {
        Self::decode(data, data.len() as u64, false).expect("validated built-in ASCII scene")
    }

    fn decode(mut file: impl Read, bytes: u64, poster: bool) -> io::Result<Self> {
        let mut header = [0; 12];
        file.read_exact(&mut header)?;
        if &header[..6] != MAGIC {
            return Err(invalid());
        }
        let field = |i: usize| u16::from_le_bytes([header[i], header[i + 1]]) as usize;
        let (w, h, n) = (field(6), field(8), field(10));
        let mut clip = Self::new(w, h)?;
        if !(1..=MAX_FRAMES).contains(&n)
            || w * h * n * 4 > MAX_BYTES
            || bytes != (12 + n * (2 + 4 * w * h)) as u64
        {
            return Err(invalid());
        }
        let n = if poster { 1 } else { n };
        clip.cells.reserve_exact(w * h * n);
        let mut data = vec![0; w * h * 4 + 2];
        let mut cells = vec![0; w * h];
        for _ in 0..n {
            file.read_exact(&mut data)?;
            for (cell, raw) in cells.iter_mut().zip(data[2..].as_chunks::<4>().0) {
                *cell = u32::from_le_bytes(*raw);
            }
            clip.push(u16::from_le_bytes([data[0], data[1]]) as u32, &cells)?;
        }
        Ok(clip)
    }
    pub fn index(&self, ms: u64) -> usize {
        if self.duration() == 0 {
            return 0;
        }
        let t = (ms % self.duration() as u64) as u32;
        self.ends.partition_point(|&end| end <= t)
    }
    pub fn words(&self, index: usize) -> Option<&[u32]> {
        let size = self.cols * self.rows;
        (index < self.count()).then(|| &self.cells[index * size..][..size])
    }
    pub fn render(&self, frame: &mut Frame, index: usize) {
        self.render_fit(frame, index, Fit::Contain);
    }
    pub fn render_fit(&self, frame: &mut Frame, index: usize, fit: Fit) {
        if let Some(words) = self.words(index) {
            draw_words(self.cols, self.rows, words, frame, fit);
        }
    }
}

pub(crate) fn render_words(width: usize, height: usize, data: &[u32], frame: &mut Frame) {
    draw_words(width, height, data, frame, Fit::Contain)
}

fn draw_words(width: usize, height: usize, data: &[u32], frame: &mut Frame, fit: Fit) {
    let (cols, rows) = (
        frame.width / frame.pitch(),
        frame.height / (frame.pitch() * 3 / 2),
    );
    if cols == 0 || rows == 0 {
        return;
    }
    // Preserve the original grid's 6:9 cells when the target uses a different pitch.
    let ratio = width as f64 * (frame.pitch() * 3 / 2) as f64
        / (height as f64 * 1.5 * frame.pitch() as f64);
    let scaled_w = ((rows as f64 * ratio).round() as usize).max(1);
    let scaled_h = ((cols as f64 / ratio).round() as usize).max(1);
    let (w, h) = match fit {
        Fit::Contain => (cols.min(scaled_w), rows.min(scaled_h)),
        Fit::Cover => (cols.max(scaled_w), rows.max(scaled_h)),
        Fit::Stretch => (cols, rows),
    };
    // Crop the virtual grid before splitting a panorama into monitor outputs.
    let left = (cols as isize - w as isize) / 2;
    let top = (rows as isize - h as isize) / 2;
    frame.draw_indexed(|_, _, i, col| {
        let x = col.wrapping_add_signed(-left);
        let y = (i as usize / cols).wrapping_add_signed(-top);
        if x >= w || y >= h {
            return Cell::default();
        }
        let sx = (2 * x + 1) * width / (2 * w);
        let sy = (2 * y + 1) * height / (2 * h);
        let value = data[sy * width + sx];
        Cell::new((value >> 24) as u8, value & 0xffffff)
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn file_round_trip_and_truncation() {
        let path = std::env::temp_dir().join(format!("glifo-test-{}.glifo", std::process::id()));
        let mut c = Clip::new(2, 1).unwrap();
        c.push(30, &[0x20ffffff, 0x2300ff00]).unwrap();
        c.push(40, &[0x2300ff00, 0x20ffffff]).unwrap();
        c.save(&path).unwrap();
        assert!(c.save(&path).is_err());
        let poster = Clip::poster(&path).unwrap();
        assert_eq!(poster.count(), 1);
        assert_eq!(poster.words(0), c.words(0));
        let copy = Clip::load(&path).unwrap();
        assert_eq!(copy.cells, c.cells);
        assert_eq!(copy.ends, c.ends);
        std::fs::OpenOptions::new()
            .write(true)
            .open(&path)
            .unwrap()
            .set_len(16)
            .unwrap();
        assert!(Clip::load(&path).is_err());
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn media_fit_crops_the_center_or_stretches_the_entire_frame() {
        let mut clip = Clip::new(4, 4).unwrap();
        let cells: Vec<u32> = (1..=16).map(|n| 0x40000000 | n).collect();
        clip.push(100, &cells).unwrap();
        for (cols, rows, first, last) in [(8, 4, 5, 12), (4, 8, 2, 15)] {
            let mut grid = Frame::for_grid(cols * 6, rows * 9, 6);
            clip.render(&mut grid, 0);
            assert!(!cells.contains(&grid.grid.as_ref().unwrap()[0]));
            for (fit, a, b) in [(Fit::Cover, first, last), (Fit::Stretch, 1, 16)] {
                clip.render_fit(&mut grid, 0, fit);
                let output = grid.grid.as_ref().unwrap();
                assert!(output.iter().all(|w| cells.contains(w)));
                assert_eq!(output[0], cells[a - 1]);
                assert_eq!(output[output.len() - 1], cells[b - 1]);
            }
        }
    }

    #[test]
    fn timing_and_validation() {
        let mut c = Clip::new(2, 1).unwrap();
        assert!(c.push(0, &[0; 2]).is_err());
        assert!(c.push(10, &[0; 2]).is_err());
        c.push(30, &[0x40ff0000; 2]).unwrap();
        c.push(40, &[0x2300ff00; 2]).unwrap();
        assert_eq!(
            [0, 29, 30, 69, 70, 170].map(|i| c.index(i)),
            [0, 0, 1, 1, 0, 1]
        );
        let mut frame = Frame::new(120, 90, 6);
        c.render(&mut frame, 1);
        assert!(frame.pixels().contains(&0x00ff00));
        assert_eq!(frame.pixels()[0], crate::BLACK);
        assert!(Clip::new(65535, 65535).is_err());
    }
}
