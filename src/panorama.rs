//! Render once into a packed grid and route only whole ASCII cells to each output.
use crate::{Cell, Frame};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Rect {
    pub fn bounds(rects: impl IntoIterator<Item = Self>) -> Option<Self> {
        let (mut left, mut top, mut right, mut bottom) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
        for r in rects {
            if r.width < 12 || r.height < 18 {
                return None;
            }
            left = left.min(r.x);
            top = top.min(r.y);
            right = right.max(r.x.checked_add(r.width)?);
            bottom = bottom.max(r.y.checked_add(r.height)?);
        }
        let width = right.checked_sub(left)?;
        let height = bottom.checked_sub(top)?;
        // Bound the worst case at the smallest pitch, even with gaps in Windows.
        if i64::from(width) * i64::from(height) > 108_000_000 {
            return None;
        }
        Some(Self {
            x: left,
            y: top,
            width,
            height,
        })
    }
    pub fn offset(self, child: Self) -> (usize, usize) {
        ((child.x - self.x) as usize, (child.y - self.y) as usize)
    }
}

impl Frame {
    /// Snap the target's centered glyph origin to the nearest source cell.
    /// No allocation in the steady state. GDI retains damage tracking.
    pub fn copy_region(&self, target: &mut Frame, offset: (usize, usize)) {
        let grid = self.grid.as_ref().expect("panorama must be a packed grid");
        let (w, h) = (self.font.w, self.font.h);
        assert!(offset.0 + target.width <= self.width && offset.1 + target.height <= self.height);
        if target.pitch() != w {
            target.change_pitch(w);
        }
        target.set_surface(self.background, self.glow);
        let stride = self.width / w;
        let cols = target.width / w;
        let rows = target.height / h;
        if cols == 0 || rows == 0 {
            return;
        }
        let snap = |p: usize, full: usize, part: usize, pitch: usize| {
            ((2 * p + part % pitch + pitch - full % pitch) / (2 * pitch))
                .min(full / pitch - part / pitch)
        };
        let x = snap(offset.0, self.width, target.width, w);
        let y = snap(offset.1, self.height, target.height, h);
        let src = &grid[y * stride + x..];
        if let Some(out) = &mut target.grid {
            for (dst, row) in out.chunks_exact_mut(cols).zip(src.chunks(stride)) {
                dst.copy_from_slice(&row[..cols]);
            }
        } else {
            target.draw_indexed(|_, _, i, col| {
                let word = src[(i as usize / cols) * stride + col];
                Cell::new((word >> 24) as u8, word & 0xffffff)
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn negative_origins_portrait_and_gaps_follow_windows() {
        let a = Rect {
            x: -1080,
            y: -420,
            width: 1080,
            height: 1920,
        };
        let b = Rect {
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
        };
        let full = Rect::bounds([b, a]).unwrap();
        assert_eq!((full.width, full.height), (3000, 1920));
        assert_eq!(full.offset(a), (0, 0));
        assert_eq!(full.offset(b), (1080, 420));
        assert!(Rect::bounds([a, Rect { x: i32::MAX, ..b }]).is_none());
        assert!(Rect::bounds([a, Rect { x: 1_000_000, ..b }]).is_none());
        assert!(Rect::bounds([]).is_none());
    }
    #[test]
    fn joined_tiles_match_the_full_grid_for_every_scene() {
        let mut full = Frame::for_grid(384, 216, 6);
        let mut tile = Frame::for_grid(192, 108, 6);
        for scene in crate::scenes::SCENES {
            for t in [0.0, 1.5] {
                scene.render(&mut full, t);
                for x in [0, 192] {
                    for y in [0, 108] {
                        full.copy_region(&mut tile, (x, y));
                        for (j, row) in tile.grid.as_ref().unwrap().chunks(32).enumerate() {
                            let i = (y / 9 + j) * 64 + x / 6;
                            assert_eq!(row, &full.grid.as_ref().unwrap()[i..i + 32], "{scene:?}");
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn odd_offsets_and_pitch_changes_match_gdi() {
        let mut grid = Frame::for_grid(641, 363, 6);
        let mut raster = Frame::new(641, 363, 6);
        for pitch in [6, 9, 12, 6] {
            let mut full = Frame::for_grid(1321, 771, pitch);
            full.set_surface(0x191132, 32);
            full.draw(|_, _, i| Cell::new(b'A' + (i % 20) as u8, i * 17));
            for offset in [(680, 408), (0, 0), (99, 28)] {
                full.copy_region(&mut grid, offset);
                full.copy_region(&mut raster, offset);
                assert_eq!(raster.background, full.background);
                assert_eq!(raster.glow, 32);
                assert_eq!(grid.pitch(), pitch);
                for (c, word) in raster.previous.iter().zip(grid.grid.as_ref().unwrap()) {
                    assert_eq!((c.glyph, c.rgb), ((word >> 24) as u8, word & 0xffffff));
                }
            }
        }
    }
}
