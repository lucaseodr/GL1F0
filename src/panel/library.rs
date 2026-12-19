use super::*;
use glifo::settings::{FPS, PITCH, Settings};

impl Panel {
    pub(super) fn group(
        &mut self,
        c: &Canvas,
        y: i32,
        title: &str,
        items: &[&str],
        action: fn(usize) -> Action,
        selected: Option<usize>,
    ) {
        let x = 828;
        c.label(Area(x, y, 280, 23), title, 15, TEXT, DT_LEFT, true);
        let w = 280;
        c.round(Area(x, y + 30, w, 40), 9, 0x101013);
        let n = items.len() as i32;
        for (i, item) in items.iter().enumerate() {
            let a = action(i);
            let pos = |j: i32| x + 3 + (w - 6) * j / n;
            let left = pos(i as i32);
            let r = Area(left, y + 33, pos(i as i32 + 1) - left, 34);
            self.hits.push((r, a));
            let on = Some(i) == selected;
            if on || self.hover == Some(a) {
                c.round(r, 7, if on { 0x3f2c24 } else { PANEL })
            }
            c.label(
                r,
                item,
                14,
                if on {
                    ACCENT
                } else if self.hover == Some(a) {
                    TEXT
                } else {
                    MUTED
                },
                DT_CENTER,
                true,
            )
        }
    }
    pub(super) fn fit_controls(&mut self, c: &Canvas, y: i32, cfg: Settings) {
        use glifo::clip::Fit;
        self.group(
            c,
            y,
            t::framing(),
            &[t::fit(), t::fill(), t::stretch()],
            Action::Fit,
            Some(cfg.fit as usize),
        );
        let hint = match cfg.fit {
            Fit::Contain => t::full_image(),
            Fit::Cover => t::crop(),
            Fit::Stretch => t::distort(),
        };
        c.label(Area(960, y, 148, 23), hint, 14, MUTED, DT_RIGHT, false);
    }
    fn inspector(&mut self, c: &Canvas, d: &Displays) {
        let screen = d.current();
        let cfg = screen.draft;
        let x = 828;

        c.round(Area(804, 96, 328, 638), 14, LINE);
        c.round(Area(805, 97, 326, 636), 13, SURFACE);
        self.appearance_tabs(c, d);
        if d.controls.interactive {
            self.interactive_inspector(c, d)
        } else if d.controls.visible {
            self.visual_inspector(c, d);
        } else {
            let media = cfg.uses_clip();
            let row = |i| if media { 166 + 73 * i } else { 181 + 87 * i };
            if media {
                self.fit_controls(c, row(0), cfg);
            }
            let first = i32::from(media);
            let profile = Settings::PROFILES
                .iter()
                .position(|&pair| pair == (cfg.fps, cfg.pitch));
            self.group(
                c,
                row(first),
                t::profile(),
                &["Eco", t::balanced(), t::smooth()],
                Action::Profile,
                profile,
            );
            if profile.is_none() {
                c.label(
                    Area(x + 80, row(first), 200, 23),
                    t::custom(),
                    13,
                    ACCENT,
                    DT_RIGHT,
                    false,
                )
            }
            self.group(
                c,
                row(first + 1),
                t::glyph_size(),
                &[t::small(), t::medium(), t::large()],
                Action::Pitch,
                Some(cfg.pitch),
            );
            self.group(
                c,
                row(first + 2),
                t::speed(),
                &[t::half_speed(), "1×", "2×"],
                Action::Speed,
                Some(cfg.speed),
            );
            self.group(
                c,
                row(first + 3),
                t::fps_limit(),
                &["12", "15", "24", "30", "60"],
                Action::Fps,
                Some(cfg.fps),
            );
            let auto = Area(x, 527, 280, 56);
            self.hits.push((auto, Action::Auto));
            c.label(
                Area(x, 531, 200, 22),
                t::auto_pause(),
                15,
                if self.hover == Some(Action::Auto) {
                    ACCENT
                } else {
                    TEXT
                },
                DT_LEFT,
                true,
            );
            c.label(
                Area(x, 555, 220, 19),
                t::fullscreen(),
                14,
                MUTED,
                DT_LEFT,
                false,
            );
            c.switch(x + 236, 541, cfg.auto_pause);
        }
        self.apply_controls(c, d);
    }
    pub(super) fn apply_controls(&mut self, c: &Canvas, d: &Displays) {
        let screen = d.current();
        let active = screen.active().is_some() || screen.reconnecting();
        let x = 828;
        c.fill(Area(x, 595, 280, 1), LINE);
        let apply = Area(x, 615, 280, 48);
        let action = Action::Apply;
        self.hits.push((apply, action));
        c.round(
            apply,
            9,
            if self.hover == Some(action) {
                0xffab7c
            } else {
                ACCENT
            },
        );
        c.icon(Area(x + 39, 615, 28, 48), '\u{e73e}', 18, DARK);
        let title = if d.wide {
            t::apply_span().to_owned()
        } else {
            t::apply_display(screen.monitor.number)
        };
        c.label(
            Area(x + 61, 615, 181, 48),
            &title,
            17,
            DARK,
            DT_CENTER,
            true,
        );
        if d.wide {
            self.button(
                c,
                Area(x, 674, 280, 39),
                if active {
                    t::stop_span()
                } else {
                    t::individual()
                },
                Action::Remove,
                false,
            );
            return;
        }
        let multi = d.screens.len() > 1;
        if multi {
            let applied = d.applied_all_until.is_some();
            self.button(
                c,
                Area(x, 674, 164, 39),
                if applied {
                    t::applied_all()
                } else {
                    t::apply_all()
                },
                Action::ApplyAll,
                applied,
            );
        }
        let remove = if multi {
            Area(x + 174, 674, 106, 39)
        } else {
            Area(x, 674, 280, 39)
        };
        if active {
            self.button(c, remove, t::remove(), Action::Remove, false)
        } else {
            c.round(remove, 8, 0x1e1e23);
            c.label(remove, t::remove(), 14, 0x797982, DT_CENTER, true)
        }
    }
    pub(super) fn playback(&mut self, c: &Canvas, d: &Displays) {
        let s = d.current();
        let cfg = s.draft;
        let a = Action::Pause;
        if d.expanded {
            let control = Area(36, 677, 46, 46);
            self.hits.push((control, a));
            c.round(
                control,
                23,
                if self.hover == Some(a) {
                    0xffab7c
                } else {
                    ACCENT
                },
            );
            c.icon(
                control,
                if s.paused { '\u{e768}' } else { '\u{e769}' },
                19,
                DARK,
            );
            c.label(
                Area(101, 676, 620, 28),
                s.display_name(),
                24,
                TEXT,
                DT_LEFT,
                true,
            );
            let title = if d.wide {
                "Panorama".to_owned()
            } else {
                t::display(s.monitor.number)
            };
            c.label(
                Area(101, 705, 620, 21),
                &format!("{title}    /    {} × {}", s.monitor.width, s.monitor.height),
                13,
                MUTED,
                DT_LEFT,
                false,
            );
            self.button(
                c,
                Area(949, 680, 178, 40),
                t::collection_back(),
                Action::Expand,
                false,
            );
            return;
        }
        let control = Area(46, 532, 40, 40);
        self.hits.push((control, a));
        c.round(
            control,
            20,
            if self.hover == Some(a) {
                0xffab7c
            } else {
                ACCENT
            },
        );
        c.icon(
            control,
            if s.paused { '\u{e768}' } else { '\u{e769}' },
            17,
            DARK,
        );
        c.label(
            Area(100, 529, 290, 28),
            s.display_name(),
            21,
            TEXT,
            DT_LEFT,
            true,
        );
        if d.playlists {
            self.playlist_caption(c, d);
            return;
        }
        let live = d.controls.live() && s.active().is_some_and(|a| a.scene == cfg.scene);
        let (status, color) = if !d.wide && d.spanning() {
            (t::span_active(), LIVE)
        } else if s.reconnecting() {
            (t::reconnect(), ACCENT)
        } else if s.paused {
            (t::paused(), MUTED)
        } else if live && !s.sleeping {
            (t::live_preview(), LIVE)
        } else if !live && s.active() != Some(cfg) {
            (t::preview(), ACCENT)
        } else if s.sleeping {
            (t::auto_pause(), MUTED)
        } else {
            (t::playing(), LIVE)
        };
        c.round(Area(101, 564, 7, 7), 4, color);
        c.label(Area(115, 556, 265, 22), status, 14, MUTED, DT_LEFT, false);
        if !d.controls.interactive
            && SCENES.get(cfg.scene) == Some(&glifo::scenes::Scene::Equalizer)
        {
            self.button(
                c,
                Area(251, 534, 151, 37),
                if s.audio {
                    t::audio_on()
                } else {
                    t::use_audio()
                },
                Action::Audio,
                s.audio,
            );
        }
        let m = &s.monitor;
        let pitch = PITCH[cfg.pitch] as i32;
        let rate = if live || s.active() == Some(cfg) {
            s.rate()
        } else {
            FPS[cfg.fps]
        };
        let info = t::cells(m.width / pitch, m.height / (pitch * 3 / 2));
        if d.wide {
            self.button(
                c,
                Area(429, 533, 189, 38),
                if cfg.interaction.particles {
                    t::particles_on()
                } else {
                    t::enable_particles()
                },
                Action::Particles,
                cfg.interaction.particles,
            );
        } else if d.catalog.detail {
            self.button(
                c,
                Area(439, 533, 175, 38),
                t::library_back(),
                Action::Browse(crate::studio::catalog::Browse::Home),
                false,
            );
        } else {
            c.label(Area(404, 530, 213, 45), &info, 13, MUTED, DT_RIGHT, false);
        }
        c.fill(Area(635, 544, 1, 16), LINE);
        c.label(
            Area(649, 530, 62, 45),
            &format!("{rate} FPS"),
            13,
            TEXT,
            DT_CENTER,
            true,
        );
        let expand = Area(722, 533, 40, 38);
        self.hits.push((expand, Action::Expand));
        if self.hover == Some(Action::Expand) {
            c.round(expand, 7, HOVER)
        }
        c.icon(expand, '\u{e740}', 18, TEXT);
    }
    pub(super) fn library(&mut self, c: &Canvas, frame: &Frame, d: &Displays) {
        c.round(Area(27, 95, 754, 491), 14, LINE);
        c.round(Area(28, 96, 752, 489), 13, SURFACE);
        if d.wide {
            self.panorama_view(c, d);
        }
        self.preview(c.dc, frame);
        self.playback(c, d);
        if d.playlists {
            self.playlist(c, d);
        } else {
            self.inspector(c, d);
        }
        if d.controls.visible {
            self.palette(c, d);
            return;
        }
        let cat = &d.catalog;
        let page = cat.compact_page(d.current().page);
        let files = page >= PAGES;
        let file_start = page.saturating_sub(PAGES) * PAGE_SIZE;
        let count = if files {
            cat.files().len().saturating_sub(file_start).min(PAGE_SIZE)
        } else {
            (SCENES.len() - page * PAGE_SIZE).min(PAGE_SIZE)
        };
        if self.catalog_key.is_some()
            || self.thumb_page != page
            || self.thumbs.len() != count
            || (files && self.file_revision != cat.revision)
        {
            self.release_images();
            self.thumb_page = page;
            self.file_revision = cat.revision;
            self.thumbs.extend((0..count).map(|i| {
                if files {
                    cat.files()[file_start + i].poster()
                } else {
                    SCENES[page * PAGE_SIZE + i].thumbnail()
                }
            }));
        }
        if files {
            self.button(
                c,
                Area(28, 600, 107, 34),
                t::view_scenes(),
                Action::Page(0),
                false,
            );
            let n = cat.file_pages();
            c.label(
                Area(175, 600, 86, 34),
                &format!("{} / {}", page - PAGES + 1, n),
                14,
                TEXT,
                DT_CENTER,
                true,
            );
            if n > 1 {
                for (x, step, glyph) in [(143, n - 1, '\u{e76b}'), (266, 1, '\u{e76c}')] {
                    let rect = Area(x, 600, 32, 34);
                    let a = Action::Page(PAGES + (page - PAGES + step) % n);
                    self.hits.push((rect, a));
                    c.round(rect, 8, if self.hover == Some(a) { HOVER } else { PANEL });
                    c.icon(rect, glyph, 14, TEXT);
                }
            }
            if count == 0 {
                c.label(
                    Area(28, 648, 752, 86),
                    t::no_files(),
                    16,
                    MUTED,
                    DT_CENTER,
                    false,
                );
            }
        } else {
            self.button(
                c,
                Area(28, 600, 135, 34),
                t::my_files(),
                Action::Page(PAGES),
                false,
            );
            for index in 0..PAGES {
                self.button(
                    c,
                    Area(169 + index as i32 * 35, 600, 31, 34),
                    &(index + 1).to_string(),
                    Action::Page(index),
                    page == index,
                );
            }
        }
        if d.busy() {
            c.label(
                Area(270, 594, 510, 42),
                t::processing(),
                15,
                ACCENT,
                DT_RIGHT,
                true,
            );
        } else {
            for (x, w, title, icon, a) in [
                (315, 139, t::open_clip(), '\u{e838}', Action::Open),
                (463, 151, t::media_style(), '\u{e790}', Action::Recipe),
                (623, 157, t::import_media(), '\u{e710}', Action::Create),
            ] {
                let r = Area(x, 600, w, 34);
                self.hits.push((r, a));
                c.round(r, 8, if self.hover == Some(a) { HOVER } else { PANEL });
                c.icon(
                    Area(x + 10, 600, 24, 34),
                    icon,
                    15,
                    if a == Action::Create { ACCENT } else { MUTED },
                );
                c.label(
                    Area(x + 41, 600, w - 44, 34),
                    title,
                    14,
                    TEXT,
                    DT_LEFT,
                    true,
                )
            }
        }
        for i in 0..count {
            let id = cat.compact_scene(page, i).unwrap();
            let name = if files {
                cat.files()[file_start + i].name.as_str()
            } else {
                SCENES[id].display_name()
            };
            let x = 28 + i as i32 * 153;
            let r = Area(x, 648, 140, 86);
            let a = Action::Scene(id);
            self.hits.push((r, a));
            let selected = cat.canonical(d.current().draft.scene) == id;
            let color = if selected {
                ACCENT
            } else if self.hover == Some(a) {
                MUTED
            } else {
                LINE
            };
            c.round(r, 10, color);
            c.picture(r.inset(if selected { 3 } else { 1 }), &self.thumbs[i], 8);
            let label_width = (name.chars().count() as i32 * 8 + 15).clamp(64, 126);
            c.round(Area(x + 7, 706, label_width, 21), 6, 0x121216);
            c.label(
                Area(x + 7, 706, label_width, 21),
                name,
                14,
                if selected { ACCENT } else { TEXT },
                DT_CENTER,
                true,
            );
            if selected {
                c.round(Area(x + 111, 656, 21, 21), 11, ACCENT);
                c.icon(Area(x + 111, 656, 21, 21), '\u{e73e}', 12, DARK);
            }
        }
    }
}
