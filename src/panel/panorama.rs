use super::*;

impl Panel {
    pub(super) fn panorama_tab(&mut self, c: &Canvas, d: &Displays) {
        let a = Action::Panorama;
        let r = Area(686, 12, 132, 47);
        self.hits.push((r, a));
        c.round(r, 9, if d.wide { 0x9e5638 } else { LINE });
        c.round(
            r.inset(1),
            8,
            if d.wide {
                TINT
            } else if self.hover == Some(a) {
                HOVER
            } else {
                PANEL
            },
        );
        let color = if d.wide { ACCENT } else { MUTED };
        c.icon(Area(692, 12, 29, 47), '\u{e7f4}', 19, color);
        c.label(
            Area(723, 12, 88, 47),
            "Panorama",
            15,
            if d.wide { ACCENT } else { TEXT },
            DT_LEFT,
            true,
        );
        if d.spanning() {
            c.round(Area(802, 19, 7, 7), 4, LIVE);
        }
    }

    pub(super) fn panorama_view(&mut self, c: &Canvas, d: &Displays) {
        let outer = self.view;
        let s = d.current();
        let b = &s.monitor;
        let scale =
            ((outer.2 - 32) as f64 / b.width as f64).min((outer.3 - 32) as f64 / b.height as f64);
        let px = |p: i32| (p as f64 * scale).round() as i32;
        let w = px(b.width).max(1);
        let h = px(b.height).max(1);
        let left = outer.0 + (outer.2 - w) / 2;
        let top = outer.1 + (outer.3 - h) / 2;
        self.view = Area(left, top, w, h);
        c.round(outer, 12, 0x0c0c10);
        for y in (outer.1 + 12..outer.1 + outer.3 - 8).step_by(16) {
            for x in (outer.0 + 12..outer.0 + outer.2 - 8).step_by(16) {
                c.fill(Area(x, y, 1, 1), 0x393940);
            }
        }
        let caption = top - outer.1 >= 62;
        if caption {
            c.label(
                Area(outer.0 + 22, outer.1 + 14, 200, 24),
                "ÁREA VIRTUAL",
                13,
                ACCENT,
                DT_LEFT,
                true,
            );
            c.label(
                Area(outer.0 + outer.2 - 310, outer.1 + 14, 288, 24),
                &format!("{} telas   /   {} × {}", s.members.len(), b.width, b.height),
                13,
                TEXT,
                DT_RIGHT,
                false,
            );
            c.label(
                Area(outer.0, outer.1 + outer.3 - 47, outer.2, 26),
                "A posição das telas segue a configuração do Windows.",
                14,
                MUTED,
                DT_CENTER,
                false,
            );
        }
        for m in &s.members {
            let x = m.x - b.x;
            let y = m.y - b.y;
            let area = Area(
                left + px(x),
                top + px(y),
                (px(x + m.width) - px(x)).max(1),
                (px(y + m.height) - px(y)).max(1),
            );
            self.tiles.push(area);
            c.round(area, 3, 0x494952);
            if caption && area.2 >= 85 {
                c.label(
                    Area(area.0 + 2, area.1 - 31, area.2 - 4, 25),
                    &format!("Tela {}", m.number),
                    14,
                    TEXT,
                    DT_LEFT,
                    true,
                );
            }
        }
    }

    pub(super) fn paint_tiles(&self, c: &Canvas, frame: &Frame) {
        // One scaled blit clipped to the monitor rectangles, including gaps.
        unsafe {
            let state = SaveDC(c.dc);
            if state == 0 {
                return;
            }
            let mask = CreateRectRgn(0, 0, 0, 0);
            for tile in &self.tiles {
                let inset = if tile.2 > 4 && tile.3 > 4 { 1 } else { 0 };
                let r = tile.inset(inset).rect(self.scale);
                let part = CreateRectRgn(r.left, r.top, r.right, r.bottom);
                CombineRgn(mask, mask, part, RGN_OR);
                DeleteObject(part);
            }
            SelectClipRgn(c.dc, mask);
            DeleteObject(mask);
            c.image(self.view, frame);
            RestoreDC(c.dc, state);
        }
    }
}
