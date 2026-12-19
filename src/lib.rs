//! ASCII cells and a reusable top-down, 32-bit RGB framebuffer.

pub mod clip;
#[cfg(windows)]
pub mod desktop;
mod font;
pub mod i18n;
pub mod interaction;
#[cfg(windows)]
pub mod meters;
pub mod painter;
pub mod panorama;
pub mod playlist;
pub mod project;
pub mod scenes;
pub mod settings;
pub mod storage;
pub mod visual;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Cell {
    pub glyph: u8,
    pub rgb: u32,
}

impl Cell {
    pub fn new(glyph: u8, rgb: u32) -> Self {
        Self { glyph, rgb }
    }
}

pub const BLACK: u32 = 0x03050a;

pub struct Frame {
    pub width: usize,
    pub height: usize,
    pixels: Vec<u32>,
    #[cfg(windows)]
    dib: Option<desktop::Dib>,
    font: font::Atlas,
    background: u32,
    glow: u32,
    previous: Vec<Cell>,
    // One word per cell for the GPU instead of a raster and a change history.
    grid: Option<Vec<u32>>,
    scene_cache: scenes::Cache,
    #[cfg(windows)]
    damage: desktop::Damage,
}

impl Frame {
    pub fn new(width: usize, height: usize, pitch: usize) -> Self {
        Self::allocate(width, height, pitch, false, false)
    }

    pub fn for_desktop(width: usize, height: usize, pitch: usize) -> Self {
        Self::allocate(width, height, pitch, true, false)
    }

    /// A grid-only frame has no CPU pixels. The high byte selects the ASCII glyph.
    pub fn for_grid(width: usize, height: usize, pitch: usize) -> Self {
        Self::allocate(width, height, pitch, false, true)
    }

    fn cell_count(&self) -> usize {
        (self.width / self.font.w) * (self.height / self.font.h)
    }

    fn allocate(width: usize, height: usize, pitch: usize, _native: bool, grid: bool) -> Self {
        let font = font::Atlas::new(pitch);
        #[cfg(windows)]
        let dib = if _native {
            desktop::Dib::new(width, height)
        } else {
            None
        };
        #[cfg(windows)]
        let mapped = dib.is_some();
        #[cfg(not(windows))]
        let mapped = false;
        let cells = (width / font.w) * (height / font.h);
        Self {
            width,
            height,
            pixels: if mapped || grid {
                Vec::new()
            } else {
                vec![BLACK; width * height]
            },
            #[cfg(windows)]
            dib,
            previous: vec![Cell::default(); if grid { 0 } else { cells }],
            grid: grid.then(|| vec![0; cells]),
            scene_cache: Default::default(),
            #[cfg(windows)]
            damage: Default::default(),
            font,
            background: BLACK,
            glow: 0,
        }
    }

    pub fn pixels(&self) -> &[u32] {
        #[cfg(windows)]
        if let Some(dib) = &self.dib {
            return dib.as_slice();
        }
        &self.pixels
    }

    pub fn pitch(&self) -> usize {
        self.font.w
    }

    pub fn change_pitch(&mut self, pitch: usize) {
        let (background, glow) = (self.background, self.glow);
        *self = Self::allocate(
            self.width,
            self.height,
            pitch,
            self.grid.is_none(),
            self.grid.is_some(),
        );
        self.set_surface(background, glow);
    }

    pub fn set_surface(&mut self, background: u32, glow: u32) {
        let (background, glow) = (background & 0xffffff, glow.min(100));
        if (self.background, self.glow) == (background, glow) {
            return;
        }
        if (self.glow == 0) != (glow == 0) {
            self.font = font::Atlas::new(self.pitch());
            if glow > 0 {
                self.font.add_halo()
            }
        }
        self.background = background;
        self.glow = glow;
        if self.grid.is_none() {
            self.previous.fill(Cell::default());
            self.pixels.fill(background);
            #[cfg(windows)]
            {
                if let Some(dib) = &mut self.dib {
                    dib.as_mut().fill(background)
                }
                self.damage = Default::default();
            }
        }
    }

    #[cfg(windows)]
    fn rasterize(&mut self) {
        if let Some(grid) = self.grid.take() {
            let mut raster = Self::for_desktop(self.width, self.height, self.pitch());
            raster.set_surface(self.background, self.glow);
            raster.draw(|_, _, index| {
                let word = grid[index as usize];
                Cell::new((word >> 24) as u8, word & 0xffffff)
            });
            *self = raster;
        }
    }

    /// Scene coordinates use the shorter side as two units. Center partial margins.
    pub fn draw(&mut self, mut sample: impl FnMut(f32, f32, u32) -> Cell) {
        self.draw_indexed(|x, y, index, _| sample(x, y, index))
    }

    fn columns(&self) -> impl Iterator<Item = f32> {
        let n = self.width / self.font.w;
        let step = self.font.w as f32 * (2.0 / self.width.min(self.height).max(1) as f32);
        (0..n).map(move |i| (i as f32 - (n as f32 - 1.) * 0.5) * step)
    }

    fn draw_indexed(&mut self, mut sample: impl FnMut(f32, f32, u32, usize) -> Cell) {
        if let Some(grid) = &mut self.grid {
            let (w, h) = (self.font.w, self.font.h);
            let (cols, rows) = (self.width / w, self.height / h);
            let scale = 2.0 / self.width.min(self.height).max(1) as f32;
            for (j, row) in grid.chunks_mut(cols.max(1)).enumerate() {
                let y = (j as f32 - (rows as f32 - 1.) * 0.5) * (h as f32 * scale);
                for (i, packed) in row.iter_mut().enumerate() {
                    let x = (i as f32 - (cols as f32 - 1.) * 0.5) * (w as f32 * scale);
                    let cell = sample(x, y, (j * cols + i) as u32, i);
                    *packed = (u32::from(cell.glyph.min(127)) << 24) | (cell.rgb & 0xffffff);
                }
            }
            return;
        }
        // Let LLVM unroll the short glyph rows used by the three desktop sizes.
        match self.font.w {
            6 => self.draw_grid(6, 9, sample),
            9 => self.draw_grid(9, 13, sample),
            12 => self.draw_grid(12, 18, sample),
            w => self.draw_grid(w, self.font.h, sample),
        }
    }

    #[inline(always)]
    fn draw_grid(
        &mut self,
        w: usize,
        h: usize,
        mut sample: impl FnMut(f32, f32, u32, usize) -> Cell,
    ) {
        let (cols, rows) = (self.width / w, self.height / h);
        let left = (self.width - cols * w) / 2;
        let top = (self.height - rows * h) / 2;
        let scale = 2.0 / self.width.min(self.height).max(1) as f32;
        // Only the halo can reach into the line spacing.
        let ink_height = if self.glow == 0 {
            (7 * h / 9).max(6 * h / 9 + 1)
        } else {
            h
        };
        let bg = self.background;
        let buffer = self.pixels.as_mut_slice();
        #[cfg(windows)]
        let buffer = self.dib.as_mut().map_or(buffer, desktop::Dib::as_mut);
        for j in 0..rows {
            #[cfg(windows)]
            let (mut first, mut last) = (cols, 0);
            let y = (j as f32 - (rows as f32 - 1.) * 0.5) * (h as f32 * scale);
            for i in 0..cols {
                let x = (i as f32 - (cols as f32 - 1.) * 0.5) * (w as f32 * scale);
                let index = j * cols + i;
                let cell = sample(x, y, index as u32, i);
                if self.previous[index] == cell {
                    continue;
                }
                self.previous[index] = cell;
                #[cfg(windows)]
                {
                    first = first.min(i);
                    last = i + 1;
                }
                let offset = (top + j * h) * self.width + left + i * w;
                let glyph = &self.font.mask(cell.glyph)[..w * ink_height];
                for (row, bits) in glyph.chunks_exact(w).enumerate() {
                    let start = offset + row * self.width;
                    let pixels = &mut buffer[start..start + w];
                    if self.glow == 0 {
                        for (pixel, &mask) in pixels.iter_mut().zip(bits) {
                            *pixel = bg ^ ((bg ^ cell.rgb) & mask);
                        }
                    } else {
                        for (pixel, &mask) in pixels.iter_mut().zip(bits) {
                            *pixel = match mask {
                                0 => bg,
                                u32::MAX => cell.rgb,
                                _ => blend(bg, cell.rgb, mask * self.glow / 100),
                            }
                        }
                    }
                }
            }
            #[cfg(windows)]
            if first < last {
                self.damage.include(
                    left + first * w,
                    top + j * h,
                    left + last * w,
                    top + j * h + ink_height,
                );
            }
        }
    }
}

fn blend(bg: u32, ink: u32, alpha: u32) -> u32 {
    let mix = |mask| (((ink & mask) * alpha + (bg & mask) * (256 - alpha)) >> 8) & mask;
    mix(0xff00ff) | mix(0xff00)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn packed_cells_match_cpu_grid() {
        for pitch in [6, 9, 12] {
            let mut grid = Frame::for_grid(641, 363, pitch);
            let mut raster = Frame::new(641, 363, pitch);
            for scene in scenes::SCENES {
                for time in [0., 0.2, 5., 0.] {
                    scene.render(&mut grid, time);
                    scene.render(&mut raster, time);
                    let words = grid.grid.as_ref().unwrap();
                    assert_eq!(words.len(), raster.previous.len());
                    for (&word, cell) in words.iter().zip(&raster.previous) {
                        assert_eq!(word >> 24, cell.glyph as u32);
                        assert_eq!(word & 0xffffff, cell.rgb);
                    }
                }
            }
        }
    }

    #[test]
    fn redraw_and_erase_without_reallocating() {
        for pitch in 3..=12 {
            let mut frame = Frame::new(137, 91, pitch);
            let ptr = frame.pixels.as_ptr();
            frame.draw(|_, _, _| Cell::new(b'@', 0xffffff));
            assert!(frame.pixels.contains(&0xffffff));
            frame.draw(|_, _, _| Cell::default());
            assert!(frame.pixels.iter().all(|&v| v == BLACK));
            assert_eq!(ptr, frame.pixels.as_ptr());
        }
    }
}
