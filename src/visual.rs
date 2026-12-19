//! Monitor-local ASCII appearance. Presets never reference files, scenes or display IDs.
use crate::{
    BLACK,
    clip::GLYPHS,
    settings::{PITCH, SPEED, Settings},
};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};
use std::{
    fs::File,
    io::{self, Read, Write},
    path::Path,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color(pub u32);
impl Color {
    pub fn hex(self) -> String {
        format!("#{:06X}", self.0)
    }
    pub fn parse(input: &str) -> Option<Self> {
        let s = input.strip_prefix('#').unwrap_or(input);
        if s.len() != 6 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        u32::from_str_radix(s, 16).ok().map(Self)
    }
}
impl Serialize for Color {
    fn serialize<S: Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        ser.serialize_str(&self.hex())
    }
}
impl<'de> Deserialize<'de> for Color {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Input {
            Hex(String),
            Rgb([u8; 3]),
        }
        match Input::deserialize(d)? {
            Input::Hex(s) => Self::parse(&s).ok_or_else(|| D::Error::custom("Use #RRGGBB")),
            Input::Rgb([r, g, b]) => Ok(Self(u32::from_be_bytes([0, r, g, b]))),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ramp([u8; 32]);
impl Ramp {
    pub fn parse(s: &str) -> Option<Self> {
        if s.len() > 32
            || !s.bytes().all(|c| GLYPHS.contains(&c))
            || (!s.is_empty() && s.trim().is_empty())
        {
            return None;
        }
        let mut bytes = [0; 32];
        bytes[..s.len()].copy_from_slice(s.as_bytes());
        Some(Self(bytes))
    }
    pub fn text(&self) -> &str {
        std::str::from_utf8(&self.0).unwrap().trim_end_matches('\0')
    }
}
impl Serialize for Ramp {
    fn serialize<S: Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        ser.serialize_str(self.text())
    }
}
impl<'de> Deserialize<'de> for Ramp {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Self::parse(&String::deserialize(d)?)
            .ok_or_else(|| D::Error::custom("Sequência ASCII inválida"))
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct Visual {
    pub palette: Option<[Color; 3]>,
    pub background: Color,
    pub glyphs: Ramp,
    pub density: i16,
    pub brightness: i16,
    pub glow: i16,
    pub zoom: i16,
    pub rotation: i16,
    pub x: i16,
    pub y: i16,
}
impl Default for Visual {
    fn default() -> Self {
        Self {
            palette: None,
            background: Color(BLACK),
            glyphs: Ramp::default(),
            density: 100,
            brightness: 100,
            glow: 0,
            zoom: 100,
            rotation: 0,
            x: 0,
            y: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Parameter {
    Density,
    Brightness,
    Glow,
    Zoom,
    Rotation,
    X,
    Y,
}
impl Parameter {
    pub fn bounds(self) -> (i16, i16) {
        match self {
            Self::Density => (10, 100),
            Self::Brightness => (0, 200),
            Self::Glow => (0, 100),
            Self::Zoom => (25, 250),
            Self::Rotation => (-180, 180),
            Self::X | Self::Y => (-100, 100),
        }
    }
    pub fn value(self, v: &Visual) -> i16 {
        let mut copy = *v;
        *self.field(&mut copy)
    }
    pub fn field(self, v: &mut Visual) -> &mut i16 {
        match self {
            Self::Density => &mut v.density,
            Self::Brightness => &mut v.brightness,
            Self::Glow => &mut v.glow,
            Self::Zoom => &mut v.zoom,
            Self::Rotation => &mut v.rotation,
            Self::X => &mut v.x,
            Self::Y => &mut v.y,
        }
    }
    pub const ALL: [Self; 7] = [
        Self::Density,
        Self::Brightness,
        Self::Glow,
        Self::Zoom,
        Self::Rotation,
        Self::X,
        Self::Y,
    ];
}

impl Visual {
    pub fn valid(&self) -> bool {
        Parameter::ALL.into_iter().all(|p| {
            let (lo, hi) = p.bounds();
            (lo..=hi).contains(&p.value(self))
        })
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Preset {
    version: u8,
    pitch: usize,
    speed: f32,
    visual: Visual,
}
impl Settings {
    pub fn reset_visual(&mut self) {
        let defaults = Self::default();
        self.visual = defaults.visual;
        self.pitch = defaults.pitch;
        self.speed = defaults.speed;
    }
    pub fn save_preset(self, path: &Path) -> io::Result<()> {
        let data = Preset {
            version: 1,
            pitch: PITCH[self.pitch],
            speed: SPEED[self.speed],
            visual: self.visual,
        };
        let json = serde_json::to_vec_pretty(&data)?;
        File::create_new(path)?.write_all(&json)
    }
    pub fn load_preset(&mut self, path: &Path) -> io::Result<()> {
        let mut data = Vec::new();
        File::open(path)?.take(16385).read_to_end(&mut data)?;
        if data.len() > 16384 {
            return Err(io::Error::other("Preset acima do limite de 16 KiB"));
        }
        let p: Preset = serde_json::from_slice(&data)?;
        let pitch = PITCH.iter().position(|&n| n == p.pitch);
        let speed = SPEED.iter().position(|&n| n == p.speed);
        match (pitch, speed) {
            (Some(pitch), Some(speed)) if p.version == 1 && p.visual.valid() => {
                self.visual = p.visual;
                self.speed = speed;
                self.pitch = pitch;
                Ok(())
            }
            _ => Err(io::Error::other(
                "Versão, tamanho, velocidade ou parâmetros inválidos",
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_rgb_hex_and_validates_the_character_set() {
        let v: Visual = serde_json::from_str(
            r##"{"palette":["#ab120e",[0,120,255],"eeffd0"],"glyphs":".+@"}"##,
        )
        .unwrap();
        assert_eq!(
            v.palette.unwrap().map(|c| c.0),
            [0xab120e, 0x0078ff, 0xeeffd0]
        );
        assert_eq!(v.glyphs.text(), ".+@");
        for invalid in [
            r#"{"background":[256,0,0]}"#,
            r#"{"glyphs":"🪐"}"#,
            r#"{"extra":1}"#,
        ] {
            assert!(serde_json::from_str::<Visual>(invalid).is_err())
        }
    }
    #[test]
    fn bundled_presets_are_loadable_and_leave_playback_limits_alone() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("presets");
        let base = Settings {
            scene: 3,
            fps: 0,
            auto_pause: false,
            ..Default::default()
        };
        let mut count = 0;
        for file in std::fs::read_dir(folder).unwrap() {
            let path = file.unwrap().path();
            if path.extension().is_some_and(|e| e == "json") {
                let mut draft = base;
                draft.load_preset(&path).unwrap();
                assert!(draft.visual.palette.is_some());
                draft.reset_visual();
                assert_eq!(base, draft);
                count += 1;
            }
        }
        assert!(count >= 3);
    }
    #[test]
    fn preset_transfer_is_scoped_and_bad_input_is_atomic() {
        let file = std::env::temp_dir().join(format!("glifo-preset-{}.json", std::process::id()));
        let src = Settings {
            scene: 2,
            speed: 2,
            pitch: 1,
            visual: Visual {
                rotation: -90,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut dest = Settings {
            scene: 4,
            fps: 1,
            auto_pause: false,
            ..Default::default()
        };
        let original = dest;
        src.save_preset(&file).unwrap();
        assert!(src.save_preset(&file).is_err());
        dest.load_preset(&file).unwrap();
        assert_eq!(
            dest,
            Settings {
                visual: src.visual,
                speed: 2,
                pitch: 1,
                ..original
            }
        );
        let before = dest;
        std::fs::write(
            &file,
            br#"{"version":1,"pitch":6,"speed":1,"visual":{"zoom":0}}"#,
        )
        .unwrap();
        assert!(dest.load_preset(&file).is_err());
        assert_eq!(dest, before);
        dest.reset_visual();
        assert_eq!(dest, original);
        std::fs::remove_file(file).unwrap()
    }
}
