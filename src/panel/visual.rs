use super::*;
use crate::studio::appearance::{Change, Field, PALETTES, colors};
use glifo::visual::{Color, Parameter, Visual};

const START: i32 = 925;
const TRACK: i32 = 132;

impl Panel {
    pub fn slider_value(&self, p: Parameter, pixel_x: i32) -> i16 {
        let (lo, hi) = p.bounds();
        let offset = ((pixel_x as f32 / self.scale).round() as i32 - START).clamp(0, TRACK);
        lo + ((offset * i32::from(hi - lo) + TRACK / 2) / TRACK) as i16
    }

    pub(super) fn appearance_tabs(&mut self, c: &Canvas, d: &Displays) {
        c.round(Area(824, 111, 288, 42), 10, BG);
        for (cmd, x, w, title, selected) in [
            (
                Change::Page(false),
                827,
                108,
                "Reprodução",
                !d.controls.live(),
            ),
            (Change::Page(true), 935, 74, "Visual", d.controls.visible),
            (
                Change::Interact,
                1009,
                100,
                "Interação",
                d.controls.interactive,
            ),
        ] {
            let area = Area(x, 114, w, 36);
            let action = Action::Visual(cmd);
            self.hits.push((area, action));
            if selected || self.hover == Some(action) {
                c.round(area, 8, if selected { TINT } else { PANEL })
            }
            c.label(
                area,
                title,
                15,
                if selected { ACCENT } else { MUTED },
                DT_CENTER,
                true,
            );
        }
    }

    pub(super) fn interactive_inspector(&mut self, c: &Canvas, d: &Displays) {
        use glifo::settings::Corner::*;
        let screen = d.current();
        let o = screen.draft.interaction;
        let x = 828;
        c.label(
            Area(x, 164, 280, 26),
            "Movimento e som",
            16,
            TEXT,
            DT_LEFT,
            true,
        );
        for (i, (title, icon, on, action)) in [
            (
                "Luz do cursor",
                '\u{e7c9}',
                o.light,
                Action::Visual(Change::Light),
            ),
            (
                "Ondas ao clicar",
                '\0',
                o.ripple,
                Action::Visual(Change::Ripple),
            ),
            (
                "Paralaxe",
                '\u{e81e}',
                o.parallax,
                Action::Visual(Change::Parallax),
            ),
            ("Áudio do PC", '\u{e767}', screen.audio, Action::Audio),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 195 + i as i32 * 38;
            let hot = self.hover == Some(action);
            self.hits.push((Area(x - 5, y, 290, 37), action));
            if hot {
                c.round(Area(x - 6, y, 292, 37), 7, PANEL)
            }
            let ink = if on { ACCENT } else { MUTED };
            if action == Action::Visual(Change::Ripple) {
                let bg = if hot { PANEL } else { SURFACE };
                for (r, col) in [(8, ink), (7, bg), (5, ink), (4, bg), (2, ink)] {
                    c.round(Area(x + 11 - r, y + 18 - r, r * 2, r * 2), r, col);
                }
            } else {
                c.icon(Area(x, y, 22, 36), icon, 16, ink)
            }
            c.label(
                Area(x + 32, y, 149, 36),
                title,
                15,
                if on || hot { TEXT } else { MUTED },
                DT_LEFT,
                false,
            );
            if action == Action::Audio {
                c.label(
                    Area(x + 155, y, 70, 36),
                    "Sessão",
                    13,
                    MUTED,
                    DT_RIGHT,
                    false,
                )
            }
            c.switch(x + 236, y + 6, on);
        }
        c.fill(Area(x, 358, 280, 1), LINE);
        c.label(
            Area(x, 369, 280, 26),
            "Indicadores",
            16,
            TEXT,
            DT_LEFT,
            true,
        );
        for (cmd, left, w, title, on) in [
            (Change::Clock, 0, 80, "Relógio", o.clock),
            (Change::Cpu, 86, 60, "CPU", o.cpu),
            (Change::Ram, 152, 61, "RAM", o.ram),
            (Change::Gpu, 219, 61, "GPU", o.gpu),
        ] {
            self.button(
                c,
                Area(x + left, 403, w, 36),
                title,
                Action::Visual(cmd),
                on,
            )
        }
        c.label(
            Area(x, 452, 280, 25),
            "Posição na tela",
            15,
            TEXT,
            DT_LEFT,
            true,
        );
        for (i, corner) in [TopLeft, TopRight, BottomLeft, BottomRight]
            .into_iter()
            .enumerate()
        {
            let left = x + i as i32 * 72;
            let r = Area(left, 483, 64, 42);
            let a = Action::Visual(Change::Place(corner));
            self.hits.push((r, a));
            let on = o.corner == corner;
            c.round(
                r,
                8,
                if self.hover == Some(a) {
                    HOVER
                } else if on {
                    TINT
                } else {
                    PANEL
                },
            );
            let color = if on { ACCENT } else { MUTED };
            let rect = Area(left + 15, 493, 34, 22);
            c.round(rect, 4, color);
            c.round(rect.inset(2), 2, SURFACE);
            c.round(
                Area(
                    left + 20 + 15 * (i as i32 % 2),
                    498 + 6 * (i as i32 / 2),
                    9,
                    6,
                ),
                2,
                color,
            );
        }
        self.button(
            c,
            Area(x, 548, 135, 36),
            "Desligar tudo",
            Action::Visual(Change::DisableEffects),
            false,
        );
        self.button(
            c,
            Area(x + 145, 548, 135, 36),
            "Reverter",
            Action::Visual(Change::RestoreEffects),
            false,
        );
    }

    pub(super) fn visual_inspector(&mut self, c: &Canvas, d: &Displays) {
        let cfg = d.current().draft;
        let v = cfg.visual;
        c.label(
            Area(828, 164, 148, 32),
            "Caracteres",
            16,
            TEXT,
            DT_LEFT,
            true,
        );
        let cycle = Action::Visual(Change::Ramp);
        self.hits.push((Area(974, 164, 134, 32), cycle));
        c.label(
            Area(974, 164, 134, 32),
            "Alternar conjunto",
            14,
            if self.hover == Some(cycle) {
                TEXT
            } else {
                ACCENT
            },
            DT_RIGHT,
            true,
        );
        let r = Area(828, 200, 280, 35);
        let edit = Action::Visual(Change::Input(Field::Glyphs));
        let typing = d.controls.input == Some(Field::Glyphs);
        self.hits.push((r, edit));
        c.round(
            r,
            7,
            if typing || self.hover == Some(edit) {
                ACCENT
            } else {
                LINE
            },
        );
        c.round(r.inset(1), 6, BG);
        let line = if typing {
            format!("{}|", d.controls.buffer)
        } else if v.glyphs.text().is_empty() {
            "Original".into()
        } else {
            v.glyphs.text().into()
        };
        c.label(Area(839, 200, 259, 35), &line, 13, TEXT, DT_LEFT, false);
        if line.len() < 28 {
            c.icon(Area(1075, 200, 28, 35), '\u{e70f}', 14, MUTED)
        }
        for (i, p) in Parameter::ALL.into_iter().enumerate() {
            let title = [
                "Densidade",
                "Brilho",
                "Glow",
                "Zoom",
                "Rotação",
                "Posição X",
                "Posição Y",
            ][i];
            let y = 263 + i as i32 * 36;
            let a = Action::Visual(Change::Slider(p));
            self.hits.push((Area(START - 9, y - 16, TRACK + 18, 32), a));
            let hot = self.hover == Some(a) || d.controls.dragging == Some(p);
            let value = p.value(&v);
            let (lo, hi) = p.bounds();
            let pos = (TRACK * i32::from(value - lo) + i32::from(hi - lo) / 2) / i32::from(hi - lo);
            c.label(
                Area(828, y - 16, 88, 32),
                title,
                15,
                if hot { TEXT } else { MUTED },
                DT_LEFT,
                false,
            );
            c.round(Area(START, y - 2, TRACK, 4), 2, HOVER);
            if pos > 0 {
                c.round(Area(START, y - 2, pos, 4), 2, ACCENT)
            }
            let radius = if hot { 8 } else { 6 };
            c.round(
                Area(START + pos - radius, y - radius, radius * 2, radius * 2),
                radius,
                if hot { TEXT } else { ACCENT },
            );
            let unit = if p == Parameter::Rotation { "°" } else { "%" };
            let reset = Action::Visual(Change::Value(p, p.value(&Visual::default())));
            let area = Area(1067, y - 16, 43, 32);
            self.hits.push((area, reset));
            c.label(
                area,
                &format!("{value}{unit}"),
                13,
                if self.hover == Some(reset) {
                    ACCENT
                } else {
                    TEXT
                },
                DT_RIGHT,
                true,
            );
        }
        let speed = ["0,5×", "1×", "2×"][cfg.speed];
        let pitch = glifo::settings::PITCH[cfg.pitch];
        self.button(
            c,
            Area(828, 509, 135, 35),
            &format!("Tamanho   {pitch} px"),
            Action::Visual(Change::Size),
            false,
        );
        self.button(
            c,
            Area(973, 509, 135, 35),
            &format!("Velocidade   {speed}"),
            Action::Visual(Change::Speed),
            false,
        );
        self.button(
            c,
            Area(828, 552, 135, 32),
            "Padrões",
            Action::Visual(Change::Reset),
            false,
        );
        self.button(
            c,
            Area(973, 552, 135, 32),
            "Reverter",
            Action::Visual(Change::Revert),
            false,
        );
    }

    pub(super) fn palette(&mut self, c: &Canvas, d: &Displays) {
        let v = d.current().draft.visual;
        c.label(Area(28, 593, 95, 41), "Paleta", 20, TEXT, DT_LEFT, true);
        let hint = match d.controls.input {
            Some(Field::Hex(_)) => "HEX de seis dígitos    ·    Enter confirma    ·    Esc cancela",
            Some(Field::Glyphs) => {
                " .:-=+*~/|xoO018XAWM%#@    ·    Enter confirma    ·    Esc cancela"
            }
            None if !d.controls.status.is_empty() => d.controls.status.as_str(),
            None => "Clique na cor para RGB ou no código para HEX",
        };
        c.label(
            Area(120, 593, 449, 41),
            hint,
            if d.controls.input == Some(Field::Glyphs) {
                12
            } else {
                14
            },
            MUTED,
            DT_RIGHT,
            false,
        );
        for i in 0..=PALETTES.len() {
            let (name, swatches) = if i == 0 {
                ("Original", [0x727282, 0xa6a6b0, 0xf4f2ef])
            } else {
                PALETTES[i - 1]
            };
            let on = if i == 0 {
                v.palette.is_none()
            } else {
                v.palette == Some(swatches.map(Color))
            };
            let a = Action::Visual(Change::Palette(i));
            let x = 28 + i as i32 * 110;
            let r = Area(x, 636, 102, 34);
            self.hits.push((r, a));
            c.round(r, 8, if on { ACCENT } else { LINE });
            c.round(
                r.inset(1),
                7,
                if self.hover == Some(a) {
                    HOVER
                } else if on {
                    TINT
                } else {
                    PANEL
                },
            );
            for (j, col) in swatches.into_iter().enumerate() {
                c.round(Area(x + 9 + j as i32 * 7, 648, 11, 11), 6, col)
            }
            c.label(
                Area(x + 36, 636, 61, 34),
                name,
                14,
                if on { ACCENT } else { TEXT },
                DT_CENTER,
                true,
            );
        }
        for (i, color) in colors(v).into_iter().enumerate() {
            let x = 28 + i as i32 * 138;
            let label = ["Sombras", "Meios-tons", "Luzes", "Fundo"][i];
            c.label(Area(x, 676, 122, 23), label, 14, MUTED, DT_LEFT, false);
            let rgb = Action::Visual(Change::Rgb(i));
            let edit = Action::Visual(Change::Input(Field::Hex(i)));
            self.hits.push((Area(x, 700, 40, 34), rgb));
            self.hits.push((Area(x + 40, 700, 88, 34), edit));
            let typing = d.controls.input == Some(Field::Hex(i));
            let active = typing || self.hover == Some(edit) || self.hover == Some(rgb);
            let r = Area(x, 700, 128, 34);
            c.round(r, 7, if active { ACCENT } else { LINE });
            c.round(r.inset(1), 6, SURFACE);
            c.round(Area(x + 6, 705, 29, 24), 5, LINE);
            c.round(Area(x + 7, 706, 27, 22), 4, color.0);
            let code = if typing {
                format!("#{}|", d.controls.buffer)
            } else if i < 3 && v.palette.is_none() {
                "Auto".into()
            } else {
                color.hex()
            };
            c.label(
                Area(x + 42, 700, 84, 34),
                &code,
                13,
                if typing { ACCENT } else { TEXT },
                DT_CENTER,
                false,
            );
        }
        c.fill(Area(587, 606, 1, 128), LINE);
        c.label(Area(607, 593, 173, 41), "Presets", 20, TEXT, DT_LEFT, true);
        for (y, title, icon, cmd) in [
            (636, "Abrir preset", '\u{e838}', Change::Open),
            (690, "Salvar preset", '\u{e74e}', Change::Save),
        ] {
            let a = Action::Visual(cmd);
            let r = Area(607, y, 173, 44);
            self.hits.push((r, a));
            c.round(r, 8, if self.hover == Some(a) { HOVER } else { PANEL });
            c.icon(Area(625, y, 26, 44), icon, 17, ACCENT);
            c.label(Area(665, y, 113, 44), title, 15, TEXT, DT_LEFT, true);
        }
    }
}
