use super::*;
use crate::studio::catalog::{Browse, COUNT, FILES, GROUPS};
use glifo::settings::{FPS, PITCH};

impl Panel {
    pub(super) fn gallery(&mut self, c: &Canvas, d: &Displays, frame: &Frame) {
        let cat = &d.catalog;
        let screen = d.current();
        let id = cat.canonical(screen.draft.scene);
        let key = (cat.revision, cat.page);
        if self.catalog_key != Some(key) {
            self.release_images();
            self.catalog_key = Some(key);
            self.thumbs.extend(cat.visible().map(|e| e.poster()));
        }
        c.label(Area(28, 91, 208, 46), "Wallpapers", 32, TEXT, DT_LEFT, true);
        let input = Area(332, 95, 270, 37);
        let search = Action::Browse(Browse::Search);
        self.hits.push((
            Area(332, 95, if cat.query.is_empty() { 270 } else { 235 }, 37),
            search,
        ));
        c.round(
            input,
            9,
            if cat.focus {
                ACCENT
            } else if self.hover == Some(search) {
                MUTED
            } else {
                LINE
            },
        );
        c.round(input.inset(1), 8, SURFACE);
        c.icon(Area(338, 95, 30, 37), '\u{e721}', 16, MUTED);
        let label = if cat.focus {
            format!("{}|", cat.query)
        } else if cat.query.is_empty() {
            "Buscar wallpaper".into()
        } else {
            cat.query.clone()
        };
        c.label(
            Area(374, 95, 188, 37),
            &label,
            15,
            if cat.focus || !cat.query.is_empty() {
                TEXT
            } else {
                MUTED
            },
            DT_LEFT,
            false,
        );
        if cat.query.is_empty() {
            c.label(Area(541, 95, 50, 37), "Ctrl F", 12, MUTED, DT_RIGHT, false);
        } else {
            let clear = Action::Browse(Browse::Clear);
            let r = Area(567, 96, 34, 35);
            self.hits.push((r, clear));
            c.icon(
                r,
                '\u{e711}',
                14,
                if self.hover == Some(clear) {
                    ACCENT
                } else {
                    TEXT
                },
            );
        }
        let add = Area(615, 95, 164, 37);
        if !d.busy() {
            self.hits.push((add, Action::Create));
        }
        c.round(
            add,
            9,
            if self.hover == Some(Action::Create) {
                HOVER
            } else {
                PANEL
            },
        );
        c.icon(Area(623, 95, 32, 37), '\u{e710}', 16, ACCENT);
        c.label(
            Area(661, 95, 116, 37),
            if d.busy() {
                "Importando…"
            } else {
                "Importar mídia"
            },
            15,
            TEXT,
            DT_LEFT,
            true,
        );
        for (i, (x, w)) in [
            (28, 55),
            (87, 74),
            (165, 95),
            (264, 93),
            (361, 72),
            (437, 123),
        ]
        .into_iter()
        .enumerate()
        {
            let a = Action::Browse(Browse::Group(i));
            let r = Area(x, 149, w, 32);
            self.hits.push((r, a));
            let on = i == cat.group;
            if on || self.hover == Some(a) {
                c.round(r, 16, if on { TINT } else { PANEL });
            }
            c.label(
                r,
                GROUPS[i],
                14,
                if on { ACCENT } else { MUTED },
                DT_CENTER,
                true,
            );
        }
        let total = cat.count();
        let first = cat.page * COUNT;
        let last = (first + COUNT).min(total);
        let range = if total == 0 {
            "0 itens".into()
        } else {
            format!("{}–{last} de {total}", first + 1)
        };
        c.label(Area(571, 150, 126, 30), &range, 13, MUTED, DT_RIGHT, false);
        for (x, dir, glyph) in [(712, -1, '\u{e76b}'), (749, 1, '\u{e76c}')] {
            let r = Area(x, 150, 30, 30);
            let enabled = if dir < 0 {
                cat.page > 0
            } else {
                cat.page + 1 < cat.pages()
            };
            let a = Action::Browse(Browse::Page(cat.page.saturating_add_signed(dir)));
            if enabled {
                self.hits.push((r, a));
            }
            c.round(
                r,
                8,
                if enabled && self.hover == Some(a) {
                    HOVER
                } else {
                    PANEL
                },
            );
            c.icon(r, glyph, 13, if enabled { TEXT } else { 0x65656b });
        }
        if total == 0 {
            c.icon(Area(28, 365, 752, 50), '\u{e721}', 32, MUTED);
            c.label(
                Area(28, 427, 752, 36),
                "Nenhum wallpaper encontrado",
                22,
                TEXT,
                DT_CENTER,
                true,
            );
            c.label(
                Area(28, 466, 752, 28),
                "Tente outra busca ou importe uma imagem, GIF ou vídeo.",
                15,
                MUTED,
                DT_CENTER,
                false,
            );
        }
        for (i, e) in cat.visible().enumerate() {
            let a = Action::Scene(e.id);
            let (x, y) = (28 + 255 * (i % 3) as i32, 197 + 183 * (i / 3) as i32);
            let r = Area(x, y, 241, 170);
            self.hits.push((r, a));
            let on = id == e.id;
            let hot = self.hover == Some(a);
            c.round(
                r,
                12,
                if on {
                    ACCENT
                } else if hot {
                    MUTED
                } else {
                    LINE
                },
            );
            let inset = if on { 2 } else { 1 };
            c.round(
                r.inset(inset),
                12 - inset,
                if on {
                    TINT
                } else if hot {
                    PANEL
                } else {
                    SURFACE
                },
            );
            c.picture(
                Area(x + inset, y + inset, 241 - 2 * inset, 130 - inset),
                &self.thumbs[i],
                10,
            );
            c.label(
                Area(x + 14, y + 129, 123, 40),
                &e.name,
                16,
                if on { ACCENT } else { TEXT },
                DT_LEFT,
                true,
            );
            c.label(
                Area(x + 135, y + 129, 92, 40),
                if e.group == FILES {
                    ".glifo"
                } else {
                    GROUPS[e.group]
                },
                13,
                MUTED,
                DT_RIGHT,
                false,
            );
            if on {
                let dot = Area(x + 206, y + 10, 24, 24);
                c.round(dot, 12, ACCENT);
                c.icon(dot, '\u{e73e}', 14, DARK);
            } else if screen
                .active()
                .is_some_and(|s| cat.canonical(s.scene) == e.id)
            {
                c.round(Area(x + 216, y + 15, 10, 10), 5, LIVE);
            }
        }
        c.round(Area(804, 96, 328, 638), 14, LINE);
        c.round(Area(805, 97, 326, 636), 13, SURFACE);
        self.view = Area(817, 109, 302, 170);
        self.preview(c.dc, frame);
        let active = screen.active() == Some(screen.draft);
        let status = if screen.paused {
            "EM PAUSA"
        } else if d.spanning() {
            "PANORAMA ATIVO"
        } else if screen.sleeping && active {
            "PAUSA AUTOMÁTICA"
        } else if active {
            "EM REPRODUÇÃO"
        } else {
            "PRÉVIA"
        };
        let ink = if active && !screen.paused && !screen.sleeping {
            LIVE
        } else {
            ACCENT
        };
        c.round(Area(829, 305, 7, 7), 4, ink);
        c.label(Area(844, 295, 185, 27), status, 13, ink, DT_LEFT, true);
        c.label(
            Area(827, 323, 198, 39),
            screen.name(),
            27,
            TEXT,
            DT_LEFT,
            true,
        );
        for (x, a, g) in [
            (
                1029,
                Action::Pause,
                if screen.paused {
                    '\u{e768}'
                } else {
                    '\u{e769}'
                },
            ),
            (1073, Action::Expand, '\u{e740}'),
        ] {
            let r = Area(x, 315, 36, 36);
            self.hits.push((r, a));
            c.round(r, 18, if self.hover == Some(a) { HOVER } else { PANEL });
            c.icon(r, g, 16, TEXT);
        }
        c.fill(Area(828, 378, 280, 1), LINE);
        let cfg = screen.draft;
        let pitch = PITCH[cfg.pitch] as i32;
        let m = &screen.monitor;
        for (i, (glyph, title, value)) in [
            (
                '\u{e7f4}',
                "Destino",
                format!("Tela {} · {}×{}", m.number, m.width, m.height),
            ),
            (
                '\u{e80a}',
                "Grade ASCII",
                format!(
                    "{} × {} células",
                    m.width / pitch,
                    m.height / (pitch * 3 / 2)
                ),
            ),
            (
                '\u{e916}',
                "Reprodução",
                format!(
                    "{} FPS   ·   {}",
                    FPS[cfg.fps],
                    ["0,5×", "1×", "2×"][cfg.speed]
                ),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            if i == 1 && cfg.uses_clip() {
                self.fit_controls(c, 422, cfg);
                break;
            }
            let y = 390 + i as i32 * 33;
            c.icon(Area(827, y, 22, 32), glyph, 15, MUTED);
            c.label(Area(858, y, 100, 32), title, 14, MUTED, DT_LEFT, false);
            c.label(Area(945, y, 163, 32), &value, 13, TEXT, DT_RIGHT, false);
        }
        let detail = Action::Browse(Browse::Detail);
        self.button(c, Area(828, 500, 280, 41), "Personalizar", detail, false);
        c.icon(Area(881, 500, 29, 41), '\u{e9e9}', 17, ACCENT);
        if !d.busy() {
            self.button(
                c,
                Area(828, 551, 134, 35),
                "Abrir .glifo",
                Action::Open,
                false,
            );
            self.button(
                c,
                Area(972, 551, 136, 35),
                "Mídia + estilo",
                Action::Recipe,
                false,
            );
        }
        self.apply_controls(c, d);
    }
}
