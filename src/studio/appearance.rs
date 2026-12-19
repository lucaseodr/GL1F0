use super::{Screen, media};
use glifo::{
    settings::Settings,
    visual::{Color, Parameter, Ramp, Visual},
};
use std::{fs, io};
use windows_sys::{
    Win32::{Foundation::HWND, UI::Controls::Dialogs::*},
    core::w,
};

pub const PALETTES: [(&str, [u32; 3]); 4] = [
    ("Neon", [0x32115f, 0xa568ff, 0x7ff9ff]),
    ("Âmbar", [0x4b1712, 0xff7329, 0xffefac]),
    ("Jade", [0x073031, 0x13cb87, 0xcaffd3]),
    ("Gelo", [0x16244b, 0x329eff, 0xe2fbff]),
];
pub const RAMPS: [&str; 4] = ["", "01", ".:+*#@", "xXoO08"];
pub fn colors(v: Visual) -> [Color; 4] {
    let [a, b, c] = v
        .palette
        .unwrap_or([Color(0x10131d), Color(0x838a96), Color(0xffffff)]);
    [a, b, c, v.background]
}
fn set_color(v: &mut Visual, i: usize, value: Color) {
    if i == 3 {
        v.background = value
    } else {
        let mut stops = colors(*v);
        stops[i] = value;
        v.palette = Some([stops[0], stops[1], stops[2]])
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Hex(usize),
    Glyphs,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Page(bool),
    Interact,
    Light,
    Ripple,
    Parallax,
    Clock,
    Cpu,
    Ram,
    Gpu,
    Place(glifo::settings::Corner),
    RestoreEffects,
    DisableEffects,
    Palette(usize),
    Rgb(usize),
    Input(Field),
    Type(char),
    Ramp,
    Slider(Parameter),
    Value(Parameter, i16),
    Size,
    Speed,
    Reset,
    Revert,
    Save,
    Open,
}
#[derive(Default)]
pub struct Controls {
    pub visible: bool,
    pub interactive: bool,
    pub input: Option<Field>,
    pub buffer: String,
    pub status: String,
    pub dragging: Option<Parameter>,
}
impl Controls {
    pub fn live(&self) -> bool {
        self.visible || self.interactive
    }
    pub fn clear(&mut self) {
        self.input = None;
        self.buffer.clear();
        self.status.clear();
        self.dragging = None;
    }
    fn type_char(&mut self, ch: char, cfg: &mut Settings) -> io::Result<()> {
        let Some(field) = self.input else {
            return Ok(());
        };
        match ch {
            '\u{1b}' => self.clear(),
            '\u{8}' => {
                self.buffer.pop();
            }
            '\r' => {
                match field {
                    Field::Hex(i) => {
                        let color = Color::parse(&self.buffer)
                            .ok_or_else(|| io::Error::other("Use seis dígitos, como #FF8855."))?;
                        set_color(&mut cfg.visual, i, color);
                    }
                    Field::Glyphs => {
                        cfg.visual.glyphs = Ramp::parse(&self.buffer).ok_or_else(|| {
                            io::Error::other(
                                "Use símbolos ASCII ou deixe vazio para usar os originais.",
                            )
                        })?;
                    }
                }
                self.clear();
            }
            _ => match field {
                Field::Hex(_) if ch.is_ascii_hexdigit() && self.buffer.len() < 6 => {
                    self.buffer.push(ch.to_ascii_uppercase())
                }
                Field::Glyphs
                    if self.buffer.len() < 32
                        && ch.is_ascii()
                        && glifo::clip::GLYPHS.contains(&(ch as u8)) =>
                {
                    self.buffer.push(ch)
                }
                _ => (),
            },
        }
        Ok(())
    }
    pub fn change(&mut self, cmd: Change, s: &mut Screen, hwnd: HWND) -> io::Result<()> {
        use Change::*;
        if let Type(ch) = cmd {
            return self.type_char(ch, &mut s.draft);
        }
        self.input = None;
        self.buffer.clear();
        self.status.clear();
        let base = s.active().unwrap_or_default();
        let cfg = &mut s.draft;
        match cmd {
            Page(on) => {
                self.visible = on;
                self.interactive = false;
            }
            Interact => {
                self.visible = false;
                self.interactive = true;
            }
            Light => cfg.interaction.light ^= true,
            Ripple => cfg.interaction.ripple ^= true,
            Parallax => cfg.interaction.parallax ^= true,
            Clock => cfg.interaction.clock ^= true,
            Cpu => cfg.interaction.cpu ^= true,
            Ram => cfg.interaction.ram ^= true,
            Gpu => cfg.interaction.gpu ^= true,
            Place(corner) => cfg.interaction.corner = corner,
            RestoreEffects => cfg.interaction = base.interaction,
            DisableEffects => {
                cfg.interaction = Default::default();
                s.audio = false;
            }
            Palette(i) => cfg.visual.palette = i.checked_sub(1).map(|j| PALETTES[j].1.map(Color)),
            Rgb(i) => {
                let mut custom = [0u32; 16];
                let bgr = |rgb: u32| rgb.swap_bytes() >> 8;
                let mut dialog = CHOOSECOLORW {
                    lStructSize: size_of::<CHOOSECOLORW>() as u32,
                    hwndOwner: hwnd,
                    rgbResult: bgr(colors(cfg.visual)[i].0),
                    lpCustColors: custom.as_mut_ptr(),
                    Flags: CC_FULLOPEN | CC_RGBINIT,
                    ..Default::default()
                };
                if unsafe { ChooseColorW(&mut dialog) } != 0 {
                    set_color(&mut cfg.visual, i, Color(bgr(dialog.rgbResult)))
                }
            }
            Input(field) => self.input = Some(field),
            Ramp => {
                let next = RAMPS
                    .iter()
                    .position(|&r| r == cfg.visual.glyphs.text())
                    .map_or(0, |i| (i + 1) % RAMPS.len());
                cfg.visual.glyphs = glifo::visual::Ramp::parse(RAMPS[next]).unwrap();
            }
            Value(p, v) => {
                let (lo, hi) = p.bounds();
                *p.field(&mut cfg.visual) = v.clamp(lo, hi)
            }
            Speed => cfg.speed = (cfg.speed + 1) % glifo::settings::SPEED.len(),
            Size => cfg.pitch = (cfg.pitch + 1) % glifo::settings::PITCH.len(),
            Reset => cfg.reset_visual(),
            Revert => {
                cfg.visual = base.visual;
                cfg.pitch = base.pitch;
                cfg.speed = base.speed
            }
            Save | Open => {
                let dir = std::env::current_exe()?.with_file_name("Presets");
                fs::create_dir_all(&dir)?;
                let filter: Vec<_> = "Preset visual (*.json)\0*.json\0\0"
                    .encode_utf16()
                    .collect();
                let file = if cmd == Save {
                    media::save_json(hwnd, &filter, &dir)
                } else {
                    media::choose(hwnd, &filter, w!("Abrir preset visual"), &dir)
                };
                if let Some(path) = file {
                    if cmd == Save {
                        cfg.save_preset(&path)?;
                        self.status = "Preset salvo".into()
                    } else {
                        cfg.load_preset(&path)?;
                        self.status = "Preset carregado".into()
                    }
                }
            }
            Slider(_) | Type(_) => (),
        }
        Ok(())
    }
}

/// A live preview may only override the look of the same scene, never its identity or scheduling.
pub(super) fn live_settings(applied: Settings, draft: Settings, live: bool) -> Settings {
    if live && draft.scene == applied.scene {
        Settings {
            interaction: draft.interaction,
            visual: draft.visual,
            fit: draft.fit,
            pitch: draft.pitch,
            speed: draft.speed,
            ..applied
        }
    } else {
        applied
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn previews_are_scoped_and_reversible() {
        let mut d = crate::studio::tests::two_displays();
        let mut controls = Controls::default();
        let screen = &mut d.screens[0];
        let original = screen.draft;
        let mut change = |cmd| controls.change(cmd, screen, std::ptr::null_mut()).unwrap();
        change(Change::Input(Field::Hex(1)));
        for ch in "#aa55ff\r".chars() {
            change(Change::Type(ch))
        }
        change(Change::Value(Parameter::Zoom, 170));
        change(Change::Speed);
        change(Change::Interact);
        change(Change::Ripple);
        change(Change::Clock);
        let mut draft = screen.draft;
        draft.fps = 0;
        let live = live_settings(original, draft, true);
        assert!(live.interaction.clock && live.interaction.ripple);
        assert_eq!(live.visual.palette.unwrap()[1], Color(0xaa55ff));
        assert_eq!(
            (live.fps, live.speed, live.visual.zoom),
            (original.fps, 2, 170)
        );
        assert_eq!(live_settings(original, draft, false), original);
        draft.scene = 3;
        assert_eq!(live_settings(original, draft, true), original);
        assert_eq!(d.screens[1].draft, original);
    }
}
