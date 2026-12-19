use glifo::i18n::t;
mod editor;
mod gallery;
mod library;
mod panorama;
mod playlist;
mod preferences;
mod visual;
use crate::studio::{Displays, editor::Edit};
use glifo::{Frame, desktop, scenes::SCENES};
use windows_sys::{
    Win32::{Foundation::*, Graphics::Gdi::*},
    core::w,
};

pub const PAGE_SIZE: usize = 5;
pub const PAGES: usize = SCENES.len().div_ceil(PAGE_SIZE);
pub const WIDTH: i32 = 1160;
pub const HEIGHT: i32 = 760;
#[path = "brand.rs"]
mod brand;
pub use brand::LOGO;
const ACCENT: u32 = 0xff8955;
const LIVE: u32 = 0x75ddb0;
const TEXT: u32 = 0xf4f2ef;
const MUTED: u32 = 0xa6a6b0;
const BG: u32 = 0x101013;
const SURFACE: u32 = 0x17171b;
const LINE: u32 = 0x333338;
const PANEL: u32 = 0x222228;
const HOVER: u32 = 0x38383f;
const TINT: u32 = 0x39251e;
const DARK: u32 = 0x23130c;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Browse(crate::studio::catalog::Browse),
    Panorama,
    Particles,
    List(crate::studio::rotation::Command),
    Visual(crate::studio::appearance::Change),
    Expand,
    Preferences,
    Toggle(crate::studio::daily::OptionKey),
    Edit(Edit),
    Open,
    Create,
    Recipe,
    Select(usize),
    Audio,
    Page(usize),
    Scene(usize),
    Profile(usize),
    Pitch(usize),
    Fit(usize),
    Speed(usize),
    Fps(usize),
    Auto,
    Apply,
    ApplyAll,
    ApplyEach,
    Pause,
    Remove,
}

#[derive(Clone, Copy)]
struct Area(i32, i32, i32, i32);
const VIEW: Area = Area(28, 96, 752, 423);
const EDIT_VIEW: Area = Area(28, 144, 752, 423);
const RIGHT: i32 = 840;
const W: i32 = 256;

impl Area {
    fn inset(self, n: i32) -> Self {
        Self(self.0 + n, self.1 + n, self.2 - 2 * n, self.3 - 2 * n)
    }
    fn rect(self, scale: f32) -> RECT {
        let f = |x: i32| (x as f32 * scale).round() as i32;
        RECT {
            left: f(self.0),
            top: f(self.1),
            right: f(self.0 + self.2),
            bottom: f(self.1 + self.3),
        }
    }
}

fn rgb(c: u32) -> u32 {
    c.swap_bytes() >> 8
}
struct Canvas {
    dc: HDC,
    scale: f32,
}
impl Canvas {
    fn round(&self, area: Area, radius: i32, color: u32) {
        let r = area.rect(self.scale);
        let diam = (2.0 * self.scale * radius as f32).round() as i32;
        unsafe {
            let pen = SelectObject(self.dc, GetStockObject(NULL_PEN));
            let brush = SelectObject(self.dc, GetStockObject(DC_BRUSH));
            SetDCBrushColor(self.dc, rgb(color));
            RoundRect(
                self.dc,
                r.left,
                r.top,
                r.right + 1,
                r.bottom + 1,
                diam,
                diam,
            );
            SelectObject(self.dc, brush);
            SelectObject(self.dc, pen);
        }
    }
    fn picture(&self, area: Area, frame: &Frame, radius: i32) {
        let r = area.rect(self.scale);
        let diameter = (2.0 * self.scale * radius as f32).round() as i32;
        unsafe {
            let saved = SaveDC(self.dc);
            let region =
                CreateRoundRectRgn(r.left, r.top, r.right + 1, r.bottom + 1, diameter, diameter);
            if saved != 0 {
                SelectClipRgn(self.dc, region);
            }
            DeleteObject(region);
            self.image(area, frame);
            if saved != 0 {
                RestoreDC(self.dc, saved);
            }
        }
    }
    fn icon(&self, r: Area, glyph: char, size: i32, color: u32) {
        self.label(r, &glyph.to_string(), size, color, DT_CENTER, false)
    }
    fn switch(&self, x: i32, y: i32, on: bool) {
        self.round(Area(x, y, 44, 24), 12, if on { ACCENT } else { 0x48494f });
        self.round(
            Area(x + if on { 23 } else { 3 }, y + 3, 18, 18),
            9,
            if on { DARK } else { TEXT },
        );
    }
    fn fill(&self, area: Area, color: u32) {
        unsafe {
            SetDCBrushColor(self.dc, rgb(color));
            FillRect(self.dc, &area.rect(self.scale), GetStockObject(DC_BRUSH));
        }
    }
    fn label(&self, area: Area, s: &str, size: i32, color: u32, align: u32, bold: bool) {
        // Empty Vec pointers are dangling. DrawTextW can inspect the first
        // UTF-16 unit even for a zero character count.
        if s.is_empty() {
            return;
        }
        let text: Vec<_> = s.encode_utf16().collect();
        let face = if text[0] >= 0xe000 && text[0] < 0xf900 {
            w!("Segoe MDL2 Assets")
        } else if size >= 24 {
            w!("Bahnschrift")
        } else if size <= 13 {
            w!("Consolas")
        } else {
            w!("Segoe UI")
        };
        unsafe {
            let font = CreateFontW(
                -(size as f32 * self.scale).round() as i32,
                0,
                0,
                0,
                if bold { 650 } else { 400 },
                0,
                0,
                0,
                1,
                0,
                0,
                CLEARTYPE_QUALITY as u32,
                0,
                face,
            );
            let old = SelectObject(self.dc, font);
            #[cfg(test)]
            if let Ok(tag) = std::env::var("GLIFO_TEST_LANGUAGE") {
                let mut rect = area.rect(self.scale);
                let width = rect.right - rect.left;
                DrawTextW(
                    self.dc,
                    text.as_ptr(),
                    text.len() as i32,
                    &mut rect,
                    DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX,
                );
                assert!(
                    rect.right - rect.left <= width,
                    "Clipped {tag} label at scale {}: {s}",
                    self.scale
                );
            }
            SetTextColor(self.dc, rgb(color));
            DrawTextW(
                self.dc,
                text.as_ptr(),
                text.len() as i32,
                &mut area.rect(self.scale),
                DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS | align,
            );
            SelectObject(self.dc, old);
            DeleteObject(font);
        }
    }
    fn image(&self, area: Area, frame: &Frame) {
        let r = area.rect(self.scale);
        unsafe {
            SetStretchBltMode(self.dc, HALFTONE);
            SetBrushOrgEx(self.dc, 0, 0, std::ptr::null_mut());
            desktop::blit(
                self.dc,
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                frame,
            );
        }
    }
}

pub struct Panel {
    pub scale: f32,
    pub hover: Option<Action>,
    hits: Vec<(Area, Action)>,
    view: Area,
    tiles: Vec<Area>,
    catalog_key: Option<(usize, usize)>,
    covers: Vec<(usize, Frame)>,
    thumb_page: usize,
    file_revision: usize,
    thumbs: Vec<Frame>,
}

impl Panel {
    pub fn new(scale: f32) -> Self {
        Self {
            scale,
            hover: None,
            hits: Vec::new(),
            view: VIEW,
            tiles: Vec::new(),
            catalog_key: None,
            covers: Vec::new(),
            thumb_page: 0,
            file_revision: 0,
            thumbs: Vec::new(),
        }
    }
    pub fn release_images(&mut self) {
        self.catalog_key = None;
        self.covers.clear();
        self.thumbs.clear();
    }
    pub fn preview_point(&self, x: i32, y: i32) -> Option<glifo::interaction::Point> {
        if !self.tiles.is_empty()
            && !self.tiles.iter().any(|t| {
                let r = t.rect(self.scale);
                (r.left..r.right).contains(&x) && (r.top..r.bottom).contains(&y)
            })
        {
            return None;
        }
        let r = self.view.rect(self.scale);
        if !(r.left..r.right).contains(&x) || !(r.top..r.bottom).contains(&y) {
            return None;
        }
        Some((
            (x - r.left) as f32 / (r.right - r.left) as f32,
            (y - r.top) as f32 / (r.bottom - r.top) as f32,
        ))
    }
    pub fn hit(&self, x: i32, y: i32) -> Option<Action> {
        self.hits.iter().find_map(|&(area, a)| {
            let r = area.rect(self.scale);
            (x >= r.left && x < r.right && y >= r.top && y < r.bottom).then_some(a)
        })
    }
    pub fn preview(&self, dc: HDC, frame: &Frame) {
        let c = Canvas {
            dc,
            scale: self.scale,
        };
        if self.tiles.is_empty() {
            c.picture(self.view, frame, 12);
        } else {
            self.paint_tiles(&c, frame);
        }
    }

    fn header(&mut self, c: &Canvas, d: &Displays) {
        c.fill(Area(0, 0, WIDTH, 72), SURFACE);
        c.fill(Area(0, 71, WIDTH, 1), LINE);
        // Pixel sun, also used for the native window icon.
        for (y, row) in LOGO.iter().enumerate() {
            for x in 0..9 {
                if row & (1 << x) != 0 {
                    c.fill(Area(27 + x * 4, 18 + y as i32 * 4, 4, 4), ACCENT);
                }
            }
        }
        c.label(Area(73, 1, 105, 70), "GL1F0", 29, TEXT, DT_LEFT, true);
        c.fill(Area(174, 22, 1, 28), LINE);
        let page = if d.preferences {
            3
        } else if d.editor.is_some() {
            2
        } else if d.playlists {
            1
        } else {
            0
        };
        for (i, (x, w, icon, title, a)) in [
            (184, 128, '\u{e80a}', t::library(), Action::Edit(Edit::Exit)),
            (
                314,
                115,
                '\u{e8fd}',
                t::playlists(),
                Action::List(crate::studio::rotation::Command::Open),
            ),
            (431, 99, '\u{e790}', t::studio(), Action::Edit(Edit::Enter)),
            (532, 148, '\u{e713}', t::preferences(), Action::Preferences),
        ]
        .into_iter()
        .enumerate()
        {
            let r = Area(x, 10, w, 52);
            let selected = page == i;
            if (!selected || (page == 0 && i == 0 && d.catalog.detail && !d.wide)) && !d.busy() {
                self.hits.push((r, a))
            }
            let color = if selected {
                ACCENT
            } else if self.hover == Some(a) {
                TEXT
            } else {
                MUTED
            };
            if selected {
                c.fill(Area(x + 10, 69, w - 20, 3), ACCENT)
            }
            c.icon(Area(x + 11, 11, 28, 50), icon, 17, color);
            c.label(
                Area(x + 40, 10, w - 40, 52),
                title,
                16,
                color,
                DT_LEFT,
                true,
            );
        }
        if d.preferences {
            c.icon(Area(937, 13, 32, 44), '\u{e774}', 17, MUTED);
            c.label(
                Area(974, 13, 158, 44),
                t::all_displays(),
                15,
                MUTED,
                DT_LEFT,
                true,
            );
            return;
        }
        let n = d.screens.len() as i32;
        let panorama = n >= 2 && page == 0;
        if panorama {
            self.panorama_tab(c, d);
        }
        let stride = ((if panorama { 314 } else { 457 }) / n).min(186);
        for (i, screen) in d.screens.iter().enumerate() {
            let x = WIDTH - 20 - (n - i as i32) * stride;
            let r = Area(x, 12, stride - 8, 47);
            let selected = !d.wide && d.selected == i;
            let a = Action::Select(i);
            self.hits.push((r, a));
            let color = if selected { ACCENT } else { MUTED };
            c.round(r, 9, if selected { 0x9e5638 } else { LINE });
            c.round(
                r.inset(1),
                8,
                if selected {
                    TINT
                } else if self.hover == Some(a) {
                    HOVER
                } else {
                    PANEL
                },
            );
            let m = &screen.monitor;
            if stride < 128 {
                c.label(r, &t::short_display(m.number), 15, color, DT_CENTER, true);
                continue;
            }
            c.icon(Area(x + 9, 12, 34, 47), '\u{e7f4}', 21, color);
            c.label(
                Area(x + 50, 15, r.2 - 51, 21),
                &t::display(m.number),
                15,
                if selected { ACCENT } else { TEXT },
                DT_LEFT,
                true,
            );
            c.label(
                Area(x + 50, 35, r.2 - 52, 18),
                &format!("{} × {}", m.width, m.height),
                12,
                MUTED,
                DT_LEFT,
                false,
            );
            if screen.active().is_some() {
                c.round(
                    Area(x + r.2 - 20, 23, 7, 7),
                    4,
                    if screen.sleeping || screen.paused {
                        MUTED
                    } else {
                        LIVE
                    },
                )
            }
        }
    }
    pub fn draw(&mut self, dc: HDC, frame: &Frame, d: &Displays) {
        let c = Canvas {
            dc,
            scale: self.scale,
        };
        self.hits.clear();
        self.tiles.clear();
        if !d.playlists {
            self.covers.clear();
        }
        unsafe {
            SetBkMode(dc, TRANSPARENT as i32);
        }
        c.fill(Area(0, 0, WIDTH, HEIGHT), BG);
        if d.expanded {
            self.view = Area(20, 16, 1120, 630);
            if d.wide {
                self.panorama_view(&c, d);
            }
            self.preview(dc, frame);
            self.hits.push((self.view, Action::Expand));
            self.playback(&c, d);
            return;
        }
        self.header(&c, d);
        if d.preferences {
            self.preferences(&c, d);
        } else if let Some(e) = &d.editor {
            self.view = EDIT_VIEW;
            self.draw_editor(&c, frame, e, d)
        } else if d.browsing() {
            self.gallery(&c, d, frame);
        } else {
            self.view = VIEW;
            self.library(&c, frame, d);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{io::Write, ptr::null_mut};
    #[test]
    fn gallery_at_every_scale() {
        check_layout(false, false, false, false, 1);
    }
    #[test]
    fn imported_media_has_fit_controls_in_gallery_and_panorama() {
        for selected in [2, 7] {
            check_layout(false, false, false, false, selected);
        }
    }
    #[test]
    fn render_panel_and_check_hit_targets() {
        for selected in [0, 5, 6, 10, 14, 15, 16] {
            check_layout(false, false, false, false, selected);
        }
    }
    #[test]
    fn playlists_render_at_all_scales() {
        for selected in [3, 8, 11] {
            check_layout(false, false, false, false, selected);
        }
    }
    #[test]
    fn panorama_preview_and_controls_follow_the_virtual_layout() {
        for selected in [9, 12, 13] {
            check_layout(false, false, selected == 13, false, selected);
        }
    }
    #[test]
    fn expanded_preview_has_a_way_back() {
        check_layout(false, false, true, false, 0);
    }

    #[test]
    fn render_studio_and_check_hit_targets() {
        check_layout(true, false, false, false, 0);
    }

    #[test]
    fn preferences_are_rendered_with_all_toggles() {
        check_layout(false, true, false, false, 0);
    }

    #[test]
    fn visual_controls_render_at_all_scales() {
        check_layout(false, false, false, true, 0);
    }
    fn check_layout(
        studio: bool,
        preferences: bool,
        expanded: bool,
        visual: bool,
        selected: usize,
    ) {
        // Allow isolated panel test runs to render each localized screenshot.
        let language = std::env::var("GLIFO_TEST_LANGUAGE")
            .ok()
            .map(|tag| serde_json::from_value::<glifo::i18n::Language>(tag.into()).unwrap());
        if let Some(language) = language {
            language.apply();
        }
        for scale in [0.8, 1.0, 1.5] {
            let mut panel = Panel::new(scale);
            let mut displays = crate::studio::tests::two_displays();
            displays.catalog.detail = !matches!(selected, 1 | 7);
            displays.screens[1].draft.scene = 4;
            displays.screens[0].draft.scene = selected;
            displays.screens[0].page = selected / PAGE_SIZE;
            if matches!(selected, 3 | 8 | 11) {
                displays.playlists = true;
                let list = &mut displays.screens[0].rotation.list;
                if selected != 3 {
                    for scene in [selected, 4, 2, 6, 12, 9] {
                        list.add(scene, SCENES[scene].name());
                    }
                    list.tracks[0].favorite = true;
                    list.tracks[2].favorite = true;
                    list.interval = 2;
                    if selected == 11 {
                        list.mode = glifo::playlist::Mode::Schedule;
                    }
                }
            }
            displays.preferences = preferences;
            if let Some(lang) = language {
                displays.daily.language = lang;
            }
            displays.expanded = expanded;
            if matches!(selected, 2 | 9 | 12 | 13) {
                if selected == 12 {
                    let b = &mut displays.screens[1].monitor;
                    b.x = -1080;
                    b.y = -420;
                    b.width = 1080;
                    b.height = 1920;
                }
                displays.edit(Action::Panorama);
                displays.edit(Action::Scene(selected));
                displays.current_mut().draft.interaction.particles = true;
            }
            let (width, height) = displays.preview_size();
            let mut frame = Frame::new(width, height, 6);
            let _fixture;
            if matches!(selected, 2 | 7) {
                _fixture = crate::studio::tests::media_preview(&mut displays, &mut frame);
            } else if selected == 6 {
                use glifo::{
                    interaction::{Input, Reactor, Readings},
                    settings::Interaction,
                };
                displays.controls.interactive = true;
                displays.screens[0].draft.interaction = Interaction {
                    clock: true,
                    cpu: true,
                    ram: true,
                    gpu: true,
                    light: true,
                    parallax: true,
                    ripple: true,
                    ..Default::default()
                };
                let mut fx = Reactor::default();
                let mut p = glifo::painter::Painter::default();
                for j in 0..=1 {
                    fx.draw(
                        &mut p,
                        &mut frame,
                        displays.current().draft,
                        Input {
                            elapsed: 0.34,
                            cursor: Some((0.26, 0.62)),
                            click: (j == 0).then_some((0.26, 0.62)),
                            readings: Readings {
                                hour: 19,
                                minute: 42,
                                cpu: Some(12),
                                ram: Some(47),
                                gpu: Some(24),
                            },
                            ..Default::default()
                        },
                        |f| SCENES[selected].render(f, 2.),
                    );
                }
            } else if displays.wide {
                use glifo::interaction::{Input, Reactor};
                let mut fx = Reactor::default();
                fx.draw(
                    &mut Default::default(),
                    &mut frame,
                    displays.current().draft,
                    Input {
                        elapsed: 0.1,
                        ..Default::default()
                    },
                    |f| SCENES[selected].render(f, 2.),
                );
            } else if displays.browsing() {
                displays.screens[0].draft.scene = 0;
                SCENES[0].render(&mut frame, 2.);
            } else if visual {
                displays.controls.visible = true;
                let style = &mut displays.screens[0].draft.visual;
                style.palette = Some(
                    crate::studio::appearance::palettes()[0]
                        .1
                        .map(glifo::visual::Color),
                );
                style.background = glifo::visual::Color(0x09091C);
                style.brightness = 115;
                style.glow = 62;
                style.zoom = 105;
                style.rotation = -12;
                glifo::painter::Painter::default()
                    .draw(&mut frame, *style, |f| SCENES[0].render(f, 2.));
            } else {
                SCENES[selected].render(&mut frame, 2.);
            }
            if studio {
                let folder = std::env::var_os("GLIFO_PANEL_FIXTURE").map(std::path::PathBuf::from);
                let scratch =
                    std::env::temp_dir().join(format!("glifo-layout-{}", std::process::id()));
                if folder.is_none() {
                    std::fs::create_dir_all(&scratch).unwrap();
                    std::fs::write(
                        scratch.join(glifo::project::LIVE),
                        include_bytes!("../presets/Constelacao.glifo-project"),
                    )
                    .unwrap();
                }
                let mut e = crate::studio::editor::Editor::from_folder(
                    folder.clone().unwrap_or_else(|| scratch.clone()),
                )
                .unwrap();
                if folder.is_none() {
                    e.edit(Edit::Seek(3000), null_mut()).unwrap();
                    std::fs::remove_file(scratch.join(glifo::project::LIVE)).unwrap();
                    std::fs::remove_dir(scratch).unwrap();
                }
                frame = Frame::new(1280, 720, 4);
                e.tick(std::time::Instant::now(), &mut frame, true, false);
                displays.editor = Some(e);
            }
            let w = (WIDTH as f32 * scale).round() as i32;
            let h = (HEIGHT as f32 * scale).round() as i32;
            unsafe {
                let dc = CreateCompatibleDC(null_mut());
                let mut data = null_mut();
                let info = BITMAPINFO {
                    bmiHeader: BITMAPINFOHEADER {
                        biWidth: w,
                        biHeight: -h,
                        biPlanes: 1,
                        biBitCount: 32,
                        biSize: size_of::<BITMAPINFOHEADER>() as u32,
                        ..Default::default()
                    },
                    ..Default::default()
                };
                let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut data, null_mut(), 0);
                assert!(!bitmap.is_null());
                let old = SelectObject(dc, bitmap);
                panel.draw(dc, &frame, &displays);
                GdiFlush();
                if scale == 1.0 && !studio && !preferences && !expanded && !visual && selected == 0
                {
                    let mut out =
                        std::io::BufWriter::new(std::fs::File::create("target/panel.ppm").unwrap());
                    write!(out, "P6\n{w} {h}\n255\n").unwrap();
                    for px in std::slice::from_raw_parts(data.cast::<u32>(), (w * h) as usize) {
                        out.write_all(&px.to_be_bytes()[1..]).unwrap();
                    }
                }
                #[cfg(feature = "mcp")]
                if scale == 1.0 {
                    let rgb: Vec<_> =
                        std::slice::from_raw_parts(data.cast::<u32>(), (w * h) as usize)
                            .iter()
                            .flat_map(|px| [(*px >> 16) as u8, (*px >> 8) as u8, *px as u8])
                            .collect();
                    let mut encoder = png::Encoder::new(
                        std::fs::File::create(if selected == 7 {
                            "target/gallery-fit.png"
                        } else if displays.browsing() {
                            "target/gallery.png"
                        } else if displays.wide {
                            match selected {
                                2 => "target/panorama-fit.png",
                                9 => "target/panorama.png",
                                12 => "target/portrait.png",
                                _ => "target/expanded-wide.png",
                            }
                        } else if visual {
                            "target/visual.png"
                        } else if expanded {
                            "target/expanded.png"
                        } else if studio {
                            "target/studio.png"
                        } else if preferences {
                            "target/preferences.png"
                        } else {
                            match selected {
                                3 => "target/empty.png",
                                8 => "target/playlist.png",
                                11 => "target/schedule.png",
                                5 => "target/page2.png",
                                6 => "target/interaction.png",
                                10 => "target/page3.png",
                                14 => "target/audio.png",
                                15 => "target/six-seven-panel.png",
                                16 => "target/ronin-panel.png",
                                _ => "target/library.png",
                            }
                        })
                        .unwrap(),
                        w as u32,
                        h as u32,
                    );
                    encoder.set_color(png::ColorType::Rgb);
                    encoder
                        .write_header()
                        .unwrap()
                        .write_image_data(&rgb)
                        .unwrap();
                }
                SelectObject(dc, old);
                DeleteObject(bitmap);
                DeleteDC(dc);
            }
            for &(area, action) in &panel.hits {
                let r = area.rect(scale);
                if r.left == r.right {
                    continue;
                }
                assert_eq!(
                    panel.hit((r.left + r.right) / 2, (r.top + r.bottom) / 2),
                    Some(action)
                );
            }
            if matches!(selected, 2 | 7) {
                for i in 0..3 {
                    assert!(panel.hits.iter().any(|h| h.1 == Action::Fit(i)));
                }
                assert!(
                    panel
                        .hits
                        .iter()
                        .any(|h| h.1 == Action::Scene(displays.current().draft.scene))
                );
                continue;
            }
            if displays.browsing() {
                assert_eq!(panel.thumbs.len(), 9);
                for a in [
                    Action::Scene(0),
                    Action::Apply,
                    Action::ApplyAll,
                    Action::Create,
                    Action::Browse(crate::studio::catalog::Browse::Detail),
                ] {
                    assert!(panel.hits.iter().any(|pair| pair.1 == a));
                }
                continue;
            }
            if displays.wide {
                assert_eq!(panel.tiles.len(), 2);
                if !expanded {
                    for cmd in [
                        Action::Panorama,
                        Action::Page(PAGES),
                        Action::Particles,
                        Action::Apply,
                        Action::Remove,
                    ] {
                        assert!(panel.hits.iter().any(|entry| entry.1 == cmd));
                    }
                    assert!(!panel.hits.iter().any(|entry| entry.1 == Action::ApplyAll));
                }
                let r = panel.view.rect(scale);
                if selected == 12 {
                    assert!(panel.preview_point(r.right - 3, r.top + 3).is_none());
                }
                let p = panel
                    .preview_point((r.left + r.right) / 2, (r.top + r.bottom) / 2)
                    .unwrap();
                assert!((p.0 - 0.5).abs() < 0.01 && (p.1 - 0.5).abs() < 0.01);
                continue;
            }
            if preferences {
                assert_eq!(
                    panel
                        .hits
                        .iter()
                        .filter(|(_, a)| matches!(a, Action::Toggle(_)))
                        .count(),
                    9
                );
                for lang in glifo::i18n::Language::ALL {
                    assert!(
                        panel.hits.iter().any(|h| h.1
                            == Action::Toggle(crate::studio::daily::OptionKey::Language(lang)))
                    );
                }
                continue;
            }
            if expanded {
                assert!(panel.hits.iter().any(|(_, a)| *a == Action::Expand));
                assert!(!panel.hits.iter().any(|(_, a)| *a == Action::Apply));
                continue;
            }
            if visual {
                use crate::studio::appearance::Change;
                for p in glifo::visual::Parameter::ALL {
                    assert!(
                        panel
                            .hits
                            .iter()
                            .any(|(_, a)| *a == Action::Visual(Change::Slider(p)))
                    );
                    assert_eq!(
                        (panel.slider_value(p, 0), panel.slider_value(p, 2500)),
                        p.bounds()
                    );
                }
                assert!(
                    !panel
                        .hits
                        .iter()
                        .any(|(_, a)| matches!(a, Action::Scene(_)))
                );
            }
            if !visual && !studio {
                assert_eq!(
                    panel.thumbs.len(),
                    PAGE_SIZE.min(SCENES.len() - panel.thumb_page * PAGE_SIZE)
                );
                assert_eq!(panel.thumb_page, selected / PAGE_SIZE);
                assert_eq!(
                    panel.hits.iter().any(|(_, a)| *a == Action::Audio),
                    matches!(selected, 6 | 14)
                );
                for i in 0..PAGES {
                    assert!(panel.hits.iter().any(|(_, a)| *a == Action::Page(i)))
                }
                for i in 0..SCENES.len() {
                    assert_eq!(
                        panel.hits.iter().any(|(_, a)| *a == Action::Scene(i)),
                        i / PAGE_SIZE == selected / PAGE_SIZE
                    )
                }
            }
            if selected == 6 {
                use crate::studio::appearance::Change;
                for cmd in [
                    Change::Light,
                    Change::Ripple,
                    Change::Parallax,
                    Change::Clock,
                    Change::Cpu,
                    Change::Ram,
                    Change::Gpu,
                    Change::RestoreEffects,
                    Change::DisableEffects,
                ] {
                    assert!(panel.hits.iter().any(|(_, a)| *a == Action::Visual(cmd)));
                }
            }
            if displays.playlists {
                use crate::studio::rotation::Command as Cmd;
                for cmd in [Cmd::Add, Cmd::Only] {
                    assert!(panel.hits.iter().any(|(_, a)| *a == Action::List(cmd)));
                }
                assert_eq!(
                    panel
                        .hits
                        .iter()
                        .any(|(_, a)| *a == Action::List(Cmd::Toggle)),
                    selected != 3
                );
                assert_eq!(
                    panel
                        .hits
                        .iter()
                        .any(|(_, a)| *a == Action::List(Cmd::Time(0))),
                    selected == 11
                );
                continue;
            }
            let expected = if studio {
                [
                    Action::Edit(Edit::Export),
                    Action::Edit(Edit::Save),
                    Action::Edit(Edit::Play),
                ]
            } else {
                [Action::Select(0), Action::Select(1), Action::ApplyAll]
            };
            for action in expected {
                assert!(panel.hits.iter().any(|entry| entry.1 == action));
            }
            assert!(!panel.hits.iter().any(|entry| entry.1 == Action::Remove));
        }
    }
}
