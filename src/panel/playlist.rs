use super::*;
use crate::studio::rotation::{Command as Cmd, ROWS};
use glifo::playlist::{Mode, Transition};

impl Panel {
    pub(super) fn playlist_caption(&mut self, c: &Canvas, d: &Displays) {
        let s = d.current();
        let r = &s.rotation;
        let list = &r.list;
        let (text, color) = if d.spanning() {
            (t::span_active(), ACCENT)
        } else if r.missing {
            (t::missing_media(), ACCENT)
        } else if s.paused {
            (t::paused(), MUTED)
        } else if list.enabled && s.sleeping {
            (t::auto_pause(), MUTED)
        } else if list.enabled && s.active().is_some_and(|a| a.scene == s.draft.scene) {
            (t::playing_list(), LIVE)
        } else {
            (t::preview(), ACCENT)
        };
        c.round(Area(101, 564, 7, 7), 4, color);
        c.label(Area(115, 556, 265, 22), text, 14, MUTED, DT_LEFT, false);
        let added = list.index(s.draft.scene).is_some();
        self.button(
            c,
            Area(400, 533, 151, 38),
            if list.favorites_only {
                t::favorites_checked()
            } else {
                t::favorites()
            },
            Action::List(Cmd::Only),
            list.favorites_only,
        );
        self.button(
            c,
            Area(561, 533, 201, 38),
            if added {
                t::show_in_list()
            } else {
                t::add_to_list()
            },
            Action::List(Cmd::Add),
            !added,
        );
    }
    fn list_icon(&mut self, c: &Canvas, a: Area, cmd: Cmd, glyph: char, color: u32) {
        let action = Action::List(cmd);
        self.hits.push((a, action));
        if self.hover == Some(action) {
            c.round(a, 7, HOVER);
        }
        c.icon(a, glyph, 15, color);
    }
    pub(super) fn playlist(&mut self, c: &Canvas, d: &Displays) {
        let s = d.current();
        let r = &s.rotation;
        let list = &r.list;
        let len = list.tracks.len();
        let timed = list.mode == Mode::Schedule;
        c.round(Area(804, 96, 328, 638), 14, LINE);
        c.round(Area(805, 97, 326, 636), 13, SURFACE);
        c.label(
            Area(828, 110, 171, 38),
            &t::playlist_display(s.monitor.number),
            20,
            TEXT,
            DT_LEFT,
            true,
        );
        if len > ROWS {
            let pages = len.div_ceil(ROWS);
            self.list_icon(
                c,
                Area(1006, 114, 30, 32),
                Cmd::Page((r.page + pages - 1) % pages),
                '\u{e76b}',
                MUTED,
            );
            c.label(
                Area(1035, 114, 44, 32),
                &format!("{}/{}", r.page + 1, pages),
                12,
                TEXT,
                DT_CENTER,
                true,
            );
            self.list_icon(
                c,
                Area(1079, 114, 30, 32),
                Cmd::Page((r.page + 1) % pages),
                '\u{e76c}',
                MUTED,
            );
        } else {
            c.label(
                Area(1000, 110, 108, 38),
                &format!(
                    "{len:02} {}",
                    if len == 1 { t::scene() } else { t::scenes() }
                ),
                13,
                MUTED,
                DT_RIGHT,
                false,
            );
        }
        if len == 0 {
            c.round(Area(826, 160, 284, 222), 10, BG);
            c.icon(Area(826, 192, 284, 46), '\u{e8fd}', 30, ACCENT);
            c.label(
                Area(826, 249, 284, 27),
                t::make_list(),
                18,
                TEXT,
                DT_CENTER,
                true,
            );
            c.label(
                Area(826, 285, 284, 22),
                t::list_hint(),
                14,
                MUTED,
                DT_CENTER,
                false,
            );
            c.label(
                Area(826, 307, 284, 22),
                t::list_hint_end(),
                14,
                MUTED,
                DT_CENTER,
                false,
            );
        }
        let start = r.page * ROWS;
        let page = &list.tracks[start..len.min(start + ROWS)];
        self.covers
            .retain(|(id, _)| page.iter().any(|t| t.scene == *id));
        for (i, t) in list.tracks.iter().enumerate().skip(start).take(ROWS) {
            let y = 155 + 47 * (i - start) as i32;
            let current = list.enabled && s.active().is_some_and(|a| a.scene == t.scene);
            let selected = t.scene == s.draft.scene;
            let preview = Action::List(Cmd::Preview(i));
            let color = if selected {
                ACCENT
            } else if list.favorites_only && !t.favorite {
                MUTED
            } else {
                TEXT
            };
            c.round(
                Area(822, y, 292, 42),
                8,
                if self.hover == Some(preview) {
                    HOVER
                } else if selected {
                    TINT
                } else {
                    PANEL
                },
            );
            if current {
                c.round(Area(822, y + 10, 3, 22), 2, LIVE);
            }
            self.list_icon(
                c,
                Area(828, y + 5, 30, 32),
                Cmd::Favorite(i),
                if t.favorite { '\u{e735}' } else { '\u{e734}' },
                if t.favorite { ACCENT } else { MUTED },
            );
            self.hits.push((Area(858, y, 156, 42), preview));
            let mut left = 863;
            if let Some(scene) = SCENES.get(t.scene) {
                if !self.covers.iter().any(|(id, _)| *id == t.scene) {
                    self.covers.push((t.scene, scene.poster(144, 81)));
                }
                if let Some((_, cover)) = self.covers.iter().find(|(id, _)| *id == t.scene) {
                    c.picture(Area(860, y + 7, 50, 28), cover, 5);
                    left = 918;
                }
            }
            c.label(
                Area(left, y, 1013 - left, 42),
                SCENES.get(t.scene).map_or(&t.name, |s| s.display_name()),
                15,
                color,
                DT_LEFT,
                true,
            );
            if timed {
                let typed = r.typing.as_ref().filter(|(idx, _)| *idx == i);
                let time = if let Some((_, digits)) = typed {
                    let t = format!("{digits:_<4}");
                    format!("{}:{}", &t[..2], &t[2..])
                } else {
                    format!("{:02}:{:02}", t.minute / 60, t.minute % 60)
                };
                self.button(
                    c,
                    Area(1014, y + 5, 60, 32),
                    &time,
                    Action::List(Cmd::Time(i)),
                    typed.is_some(),
                );
            } else {
                if i > 0 {
                    self.list_icon(
                        c,
                        Area(1014, y + 5, 30, 32),
                        Cmd::Move(i, i - 1),
                        '\u{e70e}',
                        MUTED,
                    );
                }
                if i + 1 < len {
                    self.list_icon(
                        c,
                        Area(1044, y + 5, 30, 32),
                        Cmd::Move(i, i + 1),
                        '\u{e70d}',
                        MUTED,
                    );
                }
            }
            self.list_icon(
                c,
                Area(1076, y + 5, 32, 32),
                Cmd::Delete(i),
                '\u{e711}',
                MUTED,
            );
        }
        const MODES: [Mode; 3] = [Mode::Order, Mode::Shuffle, Mode::Schedule];
        self.group(
            c,
            401,
            t::playback(),
            &[t::ordered(), t::random(), t::schedule()],
            |i| Action::List(Cmd::Mode(MODES[i])),
            MODES.iter().position(|m| *m == list.mode),
        );
        if timed {
            c.round(Area(828, 488, 280, 66), 8, BG);
            c.label(
                Area(840, 493, 258, 24),
                t::local_time(),
                15,
                ACCENT,
                DT_LEFT,
                true,
            );
            c.label(
                Area(840, 518, 258, 25),
                t::time_hint(),
                14,
                TEXT,
                DT_LEFT,
                false,
            );
        } else {
            self.group(
                c,
                484,
                t::switch_every(),
                &["15s", "1m", "5m", "15m", "30m", "1h"],
                |i| Action::List(Cmd::Interval(i)),
                Some(list.interval),
            );
        }
        const STYLES: [Transition; 3] = [Transition::Cut, Transition::Dissolve, Transition::Wipe];
        self.group(
            c,
            567,
            t::transition(),
            &[t::cut(), t::dissolve(), t::wipe()],
            |i| Action::List(Cmd::Transition(STYLES[i])),
            STYLES.iter().position(|t| *t == list.transition),
        );
        let skip = list.enabled && !timed;
        let toggle = Area(828, 661, if skip { 172 } else { 280 }, 49);
        let action = Action::List(Cmd::Toggle);
        if len != 0 {
            self.hits.push((toggle, action));
        }
        c.round(
            toggle,
            9,
            if len == 0 {
                PANEL
            } else if self.hover == Some(action) {
                0xffab7c
            } else {
                ACCENT
            },
        );
        c.label(
            toggle,
            if list.enabled {
                t::stop_list()
            } else {
                t::start_list()
            },
            17,
            if len == 0 { MUTED } else { DARK },
            DT_CENTER,
            true,
        );
        if skip {
            self.button(
                c,
                Area(1010, 661, 98, 49),
                t::next(),
                Action::List(Cmd::Next),
                false,
            );
        }
    }
}
