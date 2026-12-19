use super::*;
use crate::studio::daily::OptionKey;

impl Panel {
    pub(super) fn preferences(&mut self, c: &Canvas, d: &Displays) {
        use OptionKey::*;
        let p = &d.daily;
        c.label(
            Area(36, 94, 568, 48),
            "Preferências",
            32,
            TEXT,
            DT_LEFT,
            true,
        );
        c.round(Area(549, 113, 7, 7), 4, LIVE);
        c.label(
            Area(565, 102, 216, 29),
            "Salvamento automático",
            14,
            MUTED,
            DT_LEFT,
            false,
        );
        let options = [
            (
                Login,
                "Iniciar com o Windows",
                "Abre na bandeja quando há cenas para restaurar.",
                p.login,
                '\u{e7e8}',
            ),
            (
                Restore,
                "Restaurar cenas ao abrir",
                "Recupera os wallpapers, as playlists e o panorama ativos.",
                p.restore,
                '\u{e72c}',
            ),
            (
                Adaptive,
                "FPS adaptativo",
                "Limita a 15 FPS com 50% de cobertura e a 12 FPS a partir de 75%.",
                p.adaptive,
                '\u{ec4a}',
            ),
            (
                Games,
                "Modo jogo",
                "Pausa as telas enquanto o Windows detectar um jogo em tela cheia.",
                p.games,
                '\u{e7fc}',
            ),
            (
                Hotkeys,
                "Atalhos globais",
                "Use os atalhos de pausa e do painel mesmo com o Studio na bandeja.",
                p.hotkeys,
                '\u{e765}',
            ),
        ];
        for (y, h, title) in [
            (157, 196, "INICIALIZAÇÃO"),
            (368, 196, "DESEMPENHO"),
            (579, 132, "TECLADO"),
        ] {
            c.round(Area(34, y, 712, h), 12, LINE);
            c.round(Area(35, y + 1, 710, h - 2), 11, SURFACE);
            c.label(Area(56, y + 10, 400, 28), title, 13, ACCENT, DT_LEFT, true);
            if h > 150 {
                c.fill(Area(56, y + 117, 661, 1), LINE);
            }
        }
        for ((key, title, note, on, icon), y) in options.into_iter().zip([198, 277, 409, 488, 624])
        {
            let a = Area(44, y, 691, 74);
            let action = Action::Toggle(key);
            self.hits.push((a, action));
            if self.hover == Some(action) {
                c.round(a, 9, PANEL);
            }
            let badge = Area(56, y + 16, 41, 41);
            c.round(badge, 10, if on { TINT } else { BG });
            c.icon(badge, icon, 19, if on { ACCENT } else { MUTED });
            c.label(Area(114, y + 9, 540, 27), title, 17, TEXT, DT_LEFT, true);
            c.label(Area(114, y + 36, 545, 25), note, 15, MUTED, DT_LEFT, false);
            c.switch(674, y + 24, on);
        }
        c.round(Area(772, 103, 354, 265), 14, LINE);
        c.round(Area(773, 104, 352, 263), 13, SURFACE);
        for j in 0..7 {
            for i in 0..30 {
                let at = (i as f32 * 0.3).sin() * 2. + 3.;
                let r = (at - j as f32).abs();
                let color = if r < 0.6 {
                    ACCENT
                } else if r < 1.6 {
                    0xac5837
                } else if r < 2.6 {
                    0x603529
                } else {
                    0x312222
                };
                c.fill(
                    Area(
                        796 + 10 * i,
                        126 + j * 9,
                        if r < 1. { 7 } else { 4 },
                        if r < 1. { 6 } else { 4 },
                    ),
                    color,
                );
            }
        }
        c.label(
            Area(796, 201, 295, 32),
            "GL1F0 Studio",
            25,
            TEXT,
            DT_LEFT,
            true,
        );
        c.label(
            Area(797, 240, 288, 20),
            concat!("v", env!("CARGO_PKG_VERSION"), "   /   Windows x64"),
            13,
            MUTED,
            DT_LEFT,
            false,
        );
        c.fill(Area(797, 274, 302, 1), LINE);
        c.label(
            Area(797, 284, 310, 27),
            "© 2026 Lucas Reis - lucaseodr",
            16,
            TEXT,
            DT_LEFT,
            true,
        );
        c.label(
            Area(797, 315, 309, 26),
            "Código aberto   /   GPL-3.0-only",
            14,
            MUTED,
            DT_LEFT,
            false,
        );
        c.label(
            Area(777, 395, 343, 33),
            "Atalhos rápidos",
            21,
            TEXT,
            DT_LEFT,
            true,
        );
        for (i, (title, key)) in [
            ("Buscar na biblioteca", "Ctrl + F"),
            ("Alternar tela", "Tab"),
            ("Pausar tela", "Espaço"),
            ("Aplicar por tela", "Ctrl + Enter"),
            ("Pausar todas", "Ctrl + Alt + F9"),
            ("Mostrar painel", "Ctrl + Alt + F10"),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 443 + i as i32 * 44;
            c.label(
                Area(778, y, 168, 33),
                title,
                15,
                if i >= 4 && !p.hotkeys { MUTED } else { TEXT },
                DT_LEFT,
                false,
            );
            let w = key.len() as i32 * 8 + 24;
            let r = Area(1121 - w, y + 2, w, 29);
            c.round(r, 6, LINE);
            c.round(r.inset(1), 5, SURFACE);
            c.label(
                r,
                key,
                13,
                if i >= 4 && !p.hotkeys { MUTED } else { TEXT },
                DT_CENTER,
                true,
            );
        }
    }
}
