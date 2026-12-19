use super::*;

// Accumulate changes across every draw until the destination acknowledges a
// successful copy. Spanning gaps is cheaper than many GDI calls for star fields.
#[derive(Default)]
pub(crate) struct Damage {
    initialized: bool,
    bounds: Option<[usize; 4]>,
}

impl Damage {
    #[inline]
    pub fn include(&mut self, x: usize, y: usize, right: usize, bottom: usize) {
        self.bounds = Some(match self.bounds {
            None => [x, y, right, bottom],
            Some([l, t, r, b]) => [l.min(x), t.min(y), r.max(right), b.max(bottom)],
        });
    }
}

/// Copy a frame into a persistent, unscaled DC. Returns pixels submitted.
///
/// # Safety
/// The DC must be live on this thread and match the frame dimensions. Set
/// `refresh` on a new destination or if its previous contents were discarded.
pub unsafe fn present_dc(dc: HDC, frame: &mut Frame, refresh: bool) -> Option<usize> {
    let (w, h) = (frame.width, frame.height);
    let [l, t, r, b] = if refresh || !frame.damage.initialized {
        [0, 0, w, h]
    } else if let Some(bounds) = frame.damage.bounds {
        bounds
    } else {
        return Some(0);
    };
    let mut area = (r - l) * (b - t);
    let mut copied = false;
    unsafe {
        if let Some(dib) = &frame.dib {
            let (x, y) = (l as i32, t as i32);
            let ok = BitBlt(
                dc,
                x,
                y,
                (r - l) as i32,
                (b - t) as i32,
                dib.dc,
                x,
                y,
                SRCCOPY,
            );
            // The next render writes the same memory that GDI just read.
            copied = GdiFlush() != 0 && ok != 0;
        }
        if !copied {
            area = w * h;
            copied = blit(dc, 0, 0, w as i32, h as i32, frame);
        }
    }
    frame.damage.initialized = copied;
    frame.damage.bounds = None;
    copied.then_some(area)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Cell, scenes::SCENES};
    fn check(frame: &mut Frame, target: &Dib, refresh: bool) -> usize {
        let n = unsafe { present_dc(target.dc, frame, refresh).unwrap() };
        unsafe {
            GdiFlush();
        }
        assert!(
            frame
                .pixels()
                .iter()
                .zip(target.as_slice())
                .all(|(a, b)| a & 0xffffff == b & 0xffffff)
        );
        n
    }
    #[test]
    fn incremental_gdi_output_matches_complete_frame() {
        let (w, h) = (641, 363);
        let target = Dib::new(w, h).unwrap();
        for pitch in [6, 9, 12] {
            let mut f = Frame::for_desktop(w, h, pitch);
            assert!(f.dib.is_some());
            assert_eq!(check(&mut f, &target, false), w * h);
            f.draw(|_, _, i| {
                if i == 107 {
                    Cell::new(b'M', 0xff2244)
                } else {
                    Cell::default()
                }
            });
            assert_eq!(
                check(&mut f, &target, false),
                pitch * (7 * (pitch * 3 / 2) / 9)
            );
            assert_eq!(check(&mut f, &target, false), 0);
            assert_eq!(check(&mut f, &target, true), w * h);
            f.draw(|_, _, _| Cell::default());
            f.draw(|_, _, i| {
                if i == 0 {
                    Cell::new(b'.', 0xffffff)
                } else {
                    Cell::default()
                }
            });
            check(&mut f, &target, false);
            for scene in SCENES {
                for t in [0., 0.02, 0.8, 9.82, 0.] {
                    scene.render(&mut f, t);
                    check(&mut f, &target, false);
                    scene.render(&mut f, t);
                    assert_eq!(check(&mut f, &target, false), 0);
                }
            }
        }
    }
}
