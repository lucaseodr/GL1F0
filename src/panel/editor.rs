use super::*;
use crate::studio::editor::{COLORS, Editor};
use glifo::project::{Effect as Motion, Kind};

impl Panel {
    pub(super) fn button(&mut self, c: &Canvas, r: Area, title: &str, a: Action, active: bool) {
        self.hits.push((r, a));
        let hot = self.hover == Some(a);
        c.round(
            r,
            8,
            if hot {
                0x666670
            } else if active {
                0x73452f
            } else {
                LINE
            },
        );
        c.round(
            r.inset(1),
            7,
            if hot {
                HOVER
            } else if active {
                TINT
            } else {
                PANEL
            },
        );
        c.label(
            r,
            title,
            14,
            if active { ACCENT } else { TEXT },
            DT_CENTER,
            true,
        )
    }
    pub fn timeline(&self, dc: HDC, e: &Editor) {
        unsafe {
            SetBkMode(dc, TRANSPARENT as i32);
        }
        let c = Canvas {
            dc,
            scale: self.scale,
        };
        c.fill(Area(122, 579, 660, 42), BG);
        let duration = e.session.project().duration_ms;
        let x = |t: u32| 132 + (t * 500 / duration) as i32;
        c.round(Area(132, 599, 500, 4), 2, HOVER);
        c.fill(Area(132, 599, x(e.time) - 132, 4), ACCENT);
        for i in 0..=10 {
            c.fill(Area(132 + 50 * i, 596, 1, 10), MUTED)
        }
        if let Some(layer) = e.layer() {
            for k in &layer.keys {
                c.fill(Area(x(k.ms) - 3, 596, 7, 9), 0xffb664)
            }
        }
        c.round(Area(x(e.time) - 6, 594, 13, 13), 7, TEXT);
        c.round(Area(x(e.time) - 3, 597, 7, 7), 4, ACCENT);
        c.label(
            Area(635, 583, 145, 34),
            &format!(
                "{:.2} / {:.2} s",
                e.time as f32 / 1000.,
                duration as f32 / 1000.
            ),
            13,
            TEXT,
            DT_RIGHT,
            false,
        );
    }
    pub(super) fn draw_editor(&mut self, c: &Canvas, frame: &Frame, e: &Editor, d: &Displays) {
        use Edit::*;
        let p = e.session.project();
        let button = |s: &mut Self, x, y, w, title: &str, edit, active| {
            s.button(c, Area(x, y, w, 32), title, Action::Edit(edit), active)
        };
        c.round(Area(804, 96, 328, 638), 14, LINE);
        c.round(Area(805, 97, 326, 636), 13, SURFACE);
        for (x, w, title, a) in [
            (28, 82, "Novo", New),
            (118, 82, "Abrir", Open),
            (208, 116, "Salvar cópia", Save),
            (350, 96, "Desfazer", Undo),
            (454, 96, "Refazer", Redo),
        ] {
            let icon = match a {
                New => '\u{e710}',
                Open => '\u{e838}',
                Save => '\u{e74e}',
                Undo => '\u{e7a7}',
                _ => '\u{e7a6}',
            };
            let enabled = match a {
                Undo => e.can_undo(),
                Redo => e.can_redo(),
                _ => true,
            };
            let r = Area(x, 94, w, 36);
            let action = Action::Edit(a);
            if enabled {
                self.hits.push((r, action));
            }
            c.round(
                r,
                8,
                if self.hover == Some(action) && enabled {
                    HOVER
                } else {
                    PANEL
                },
            );
            c.icon(
                Area(x + 4, 94, 26, 36),
                icon,
                15,
                if enabled { MUTED } else { 0x666671 },
            );
            c.label(
                Area(x + 30, 94, w - 32, 36),
                title,
                14,
                if enabled { TEXT } else { 0x8a8a98 },
                DT_LEFT,
                true,
            );
        }
        let export = Area(570, 94, 210, 36);
        self.hits.push((export, Action::Edit(Export)));
        c.round(
            export,
            8,
            if self.hover == Some(Action::Edit(Export)) {
                0xffab7c
            } else {
                ACCENT
            },
        );
        c.label(
            export,
            &format!("Exportar para a tela {}", d.current().monitor.number),
            15,
            DARK,
            DT_CENTER,
            true,
        );
        c.round(EDIT_VIEW.inset(-1), 12, LINE);
        self.preview(c.dc, frame);
        button(
            self,
            28,
            584,
            88,
            if e.playing { "Pausar" } else { "Reproduzir" },
            Play,
            true,
        );
        self.timeline(c.dc, e);
        for i in 0..=500 {
            let mut ms = i * p.duration_ms / 500;
            if let Some(l) = e.layer()
                && let Some(k) = l.keys.iter().min_by_key(|k| k.ms.abs_diff(ms))
                && k.ms.abs_diff(ms) < p.duration_ms / 80
            {
                ms = k.ms
            }
            self.hits
                .push((Area(132 + i as i32, 584, 1, 32), Action::Edit(Seek(ms))))
        }
        c.label(
            Area(28, 627, 100, 32),
            "ADICIONAR",
            13,
            MUTED,
            DT_LEFT,
            true,
        );
        for (x, w, title, a) in [
            (124, 83, "Mídia", Action::Create),
            (213, 76, ".glifo", Action::Open),
            (295, 83, "Texto", Action::Edit(Add(Kind::Text))),
            (384, 97, "Desenho", Action::Edit(Add(Kind::Drawing))),
            (487, 100, "Estrelas", Action::Edit(Add(Kind::Stars))),
            (593, 107, "Partículas", Action::Edit(Add(Kind::Particles))),
        ] {
            self.button(
                c,
                Area(x + (x - 124) * 14 / 100, 627, w + 12, 36),
                title,
                a,
                false,
            )
        }
        c.fill(Area(28, 677, 752, 1), LINE);
        let status = if d.busy() {
            "Convertendo mídia…"
        } else if e.typing {
            if e.layer().is_some_and(|l| l.kind == Kind::Drawing) {
                "Digite .:+*xoOX#@  •  Enter muda a linha  •  Esc conclui"
            } else {
                "Digite o texto ASCII  •  Enter conclui"
            }
        } else {
            &e.status
        };
        c.label(Area(28, 687, 490, 36), status, 14, ACCENT, DT_LEFT, false);
        c.label(
            Area(527, 687, 112, 36),
            "DURAÇÃO",
            13,
            MUTED,
            DT_RIGHT,
            true,
        );
        button(self, 652, 689, 60, "− 1 s", Duration(-1000), false);
        button(self, 720, 689, 60, "+ 1 s", Duration(1000), false);

        c.icon(Area(RIGHT - 4, 108, 26, 44), '\u{e81e}', 20, ACCENT);
        c.label(
            Area(RIGHT + 30, 108, 115, 44),
            "Camadas",
            21,
            TEXT,
            DT_LEFT,
            true,
        );
        c.label(
            Area(RIGHT + 135, 109, 54, 44),
            &format!("{:02}/12", p.layers.len()),
            13,
            MUTED,
            DT_CENTER,
            false,
        );
        c.fill(Area(RIGHT, 160, W, 1), LINE);
        let n = p.layers.len();
        let low = e.selected.saturating_sub(2).min(n.saturating_sub(4));
        if low + 4 < n {
            button(self, 1030, 114, 30, "↑", Select(low + 4), false)
        }
        if low > 0 {
            button(self, 1066, 114, 30, "↓", Select(low - 1), false)
        }
        for (row, i) in (low..(low + 4).min(n)).rev().enumerate() {
            let l = &p.layers[i];
            let y = 173 + row as i32 * 34;
            let label = match l.kind {
                Kind::Clip => l.source.trim_end_matches(".glifo"),
                Kind::Stars => "Estrelas",
                Kind::Particles => "Partículas",
                Kind::Text if !l.source.is_empty() => &l.source,
                Kind::Text => "Texto",
                Kind::Drawing => "Desenho ASCII",
            };
            let r = Area(RIGHT, y, W, 30);
            let a = Action::Edit(Select(i));
            self.hits.push((r, a));
            c.round(
                r,
                6,
                if self.hover == Some(a) {
                    HOVER
                } else if i == e.selected {
                    TINT
                } else {
                    PANEL
                },
            );
            let icon = match l.kind {
                Kind::Stars => '\u{e734}',
                Kind::Particles => '\u{e945}',
                Kind::Text => '\u{e8d2}',
                Kind::Drawing => '\u{e70f}',
                Kind::Clip => '\u{eb9f}',
            };
            c.icon(Area(RIGHT + 5, y, 25, 30), icon, 15, l.color);
            c.label(
                Area(RIGHT + 36, y, 166, 30),
                label,
                15,
                if l.visible { TEXT } else { MUTED },
                DT_LEFT,
                true,
            );
            c.label(
                Area(RIGHT + 203, y, 41, 30),
                if !l.visible {
                    "OFF"
                } else if !l.keys.is_empty() {
                    "◆"
                } else {
                    ""
                },
                14,
                ACCENT,
                DT_RIGHT,
                false,
            );
        }
        let Some(l) = e.layer() else {
            c.label(
                Area(RIGHT, 182, W, 33),
                "Adicione uma camada",
                18,
                TEXT,
                DT_LEFT,
                true,
            );
            c.label(
                Area(RIGHT, 217, W, 33),
                "Use as opções abaixo da prévia.",
                15,
                MUTED,
                DT_LEFT,
                false,
            );
            return;
        };
        for (x, w, title, a) in [
            (840, 44, "↑", Move(1)),
            (890, 44, "↓", Move(-1)),
            (
                940,
                76,
                if l.visible { "Ocultar" } else { "Exibir" },
                Toggle,
            ),
            (1022, 74, "Excluir", Delete),
        ] {
            button(self, x, 313, w, title, a, false)
        }
        c.fill(Area(RIGHT, 359, W, 1), LINE);
        let input = matches!(l.kind, Kind::Text | Kind::Drawing);
        c.label(
            Area(RIGHT, 367, 155, 32),
            if e.playing || e.time == 0 {
                "POSIÇÃO BASE"
            } else {
                "QUADRO-CHAVE"
            },
            13,
            MUTED,
            DT_LEFT,
            true,
        );
        if input {
            button(
                self,
                994,
                367,
                102,
                if e.typing { "Concluir" } else { "Digitar" },
                Type,
                e.typing,
            )
        }
        let pose = if e.playing {
            l.pose
        } else {
            l.at(e.time, p.duration_ms)
        };
        for (i, (name, v, step)) in [
            ("Horizontal", pose.x, 4),
            ("Vertical", pose.y, 2),
            ("Escala", pose.scale, 10),
            ("Opacidade", pose.opacity, 10),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 405 + i as i32 * 39;
            c.label(Area(RIGHT, y, 95, 32), name, 15, TEXT, DT_LEFT, false);
            c.label(
                Area(934, y, 66, 32),
                &format!("{v}{}", if i >= 2 { "%" } else { "" }),
                13,
                ACCENT,
                DT_RIGHT,
                true,
            );
            button(self, 1013, y, 38, "−", Adjust(i, -step), false);
            button(self, 1058, y, 38, "+", Adjust(i, step), false)
        }
        for (i, color) in COLORS.into_iter().enumerate() {
            let r = Area(RIGHT + i as i32 * 33, 571, 25, 23);
            let a = Action::Edit(Color(color));
            self.hits.push((r, a));
            if l.color == color || self.hover == Some(a) {
                c.round(r.inset(-3), 8, TEXT);
                c.round(r.inset(-1), 7, BG)
            }
            c.round(r, 6, color)
        }
        let effect = match l.effect {
            Motion::None => "Efeito • nenhum",
            Motion::Float => "Efeito • flutuar",
            Motion::Pulse => "Efeito • pulsar",
        };
        button(
            self,
            RIGHT,
            621,
            W,
            effect,
            Effect,
            l.effect != Motion::None,
        );
        let key = l.keys.iter().any(|k| k.ms == e.time);
        button(
            self,
            RIGHT,
            668,
            W,
            if key && !e.playing {
                "Remover quadro-chave"
            } else {
                "+ Quadro-chave"
            },
            Key,
            true,
        );
    }
}
