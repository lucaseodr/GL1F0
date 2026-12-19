use super::{Layer, Readings};
use crate::settings::{Corner, Interaction};

// A 3x5 stencil of ASCII cells stays legible even at the large pitch.
fn rows(ch: u8) -> [u8; 5] {
    match ch {
        b'0' => [7, 5, 5, 5, 7],
        b'1' => [2, 6, 2, 2, 7],
        b'2' => [7, 1, 7, 4, 7],
        b'3' => [7, 1, 7, 1, 7],
        b'4' => [5, 5, 7, 1, 1],
        b'5' => [7, 4, 7, 1, 7],
        b'6' => [7, 4, 7, 5, 7],
        b'7' => [7, 1, 2, 2, 2],
        b'8' => [7, 5, 7, 5, 7],
        b'9' => [7, 5, 7, 1, 7],
        b':' => [0, 2, 0, 2, 0],
        b'-' => [0, 0, 7, 0, 0],
        b'%' => [5, 1, 2, 4, 5],
        b'C' => [7, 4, 4, 4, 7],
        b'P' => [7, 5, 7, 4, 4],
        b'U' => [5, 5, 5, 5, 7],
        b'G' => [7, 4, 5, 5, 7],
        b'R' => [6, 5, 6, 5, 5],
        b'A' => [2, 5, 7, 5, 5],
        b'M' => [5, 7, 7, 5, 5],
        _ => [0; 5],
    }
}
fn digits(n: u8) -> [u8; 2] {
    [b'0' + n / 10, b'0' + n % 10]
}
fn percent(value: Option<u8>) -> [u8; 4] {
    match value {
        None => *b" -- ",
        Some(100..) => *b"100%",
        Some(n) => {
            let [a, b] = digits(n);
            [if n < 10 { b' ' } else { a }, b, b'%', b' ']
        }
    }
}

impl Layer<'_> {
    fn text(&mut self, x: usize, y: usize, text: &[u8], ink: u32) {
        for (j, &ch) in text.iter().enumerate() {
            for (dy, mask) in rows(ch).into_iter().enumerate() {
                for dx in 0..3 {
                    if mask & (4 >> dx) != 0 {
                        self.cells[(y + dy) * self.cols + x + j * 4 + dx] = ink;
                    }
                }
            }
        }
    }

    pub(super) fn hud(&mut self, cfg: Interaction, data: Readings) {
        let count = usize::from(cfg.cpu) + usize::from(cfg.ram) + usize::from(cfg.gpu);
        let w = if count > 0 { 35 } else { 23 };
        let h = 7 * (count + usize::from(cfg.clock)) + 2;
        if self.cols < w || self.rows < h {
            return;
        }
        let right = matches!(cfg.corner, Corner::TopRight | Corner::BottomRight);
        let bottom = matches!(cfg.corner, Corner::BottomLeft | Corner::BottomRight);
        let margin = 3.min(self.cols - w).min(self.rows - h);
        let x = if right {
            self.cols - w - margin
        } else {
            margin
        };
        let y = if bottom {
            self.rows - h - margin
        } else {
            margin
        };
        for j in y..y + h {
            let line = &mut self.cells[j * self.cols + x..j * self.cols + x + w];
            line.fill(0);
            if j == y || j == y + h - 1 {
                line.fill(0x2d49627b);
                line[0] = 0x2b92cddd;
                line[w - 1] = 0x2b92cddd;
            }
        }
        let mut top = y + 2;
        if cfg.clock {
            let [a, b] = digits(data.hour);
            let [c, d] = digits(data.minute);
            self.text(x + (w - 19) / 2, top, &[a, b, b':', c, d], 0x40fff5df);
            top += 7
        }
        for (show, name, value, col) in [
            (cfg.cpu, b"CPU", data.cpu, 0x237df7cd),
            (cfg.ram, b"RAM", data.ram, 0x2378beff),
            (cfg.gpu, b"GPU", data.gpu, 0x23ff965f),
        ] {
            if !show {
                continue;
            }
            self.text(x + 2, top, name, col);
            self.text(x + 18, top, &percent(value), 0x23f2f3fa);
            top += 7;
        }
    }
}
