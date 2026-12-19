//! The UI selects one of the embedded catalogs before creating the window.
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU8, Ordering};

static ACTIVE: AtomicU8 = AtomicU8::new(0);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    #[serde(rename = "pt-BR")]
    Portuguese,
    #[serde(rename = "en")]
    English,
    #[serde(rename = "es")]
    Spanish,
    #[default]
    #[serde(other)]
    Auto,
}

impl Language {
    pub const ALL: [Self; 4] = [Self::Auto, Self::Portuguese, Self::English, Self::Spanish];

    fn resolve(self, lang_id: u16) -> Self {
        match self {
            Self::Auto => match lang_id & 0x03ff {
                0x16 => Self::Portuguese,
                0x0a => Self::Spanish,
                _ => Self::English,
            },
            fixed => fixed,
        }
    }

    pub fn apply(self) {
        #[cfg(windows)]
        let id = unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() };
        #[cfg(not(windows))]
        let id = 0;
        ACTIVE.store(self.resolve(id) as u8, Ordering::Relaxed);
    }
}

pub fn active_tag() -> &'static str {
    ["pt-BR", "en", "es"][index()]
}

fn index() -> usize {
    ACTIVE.load(Ordering::Relaxed) as usize
}

pub mod t {
    include!(concat!(env!("OUT_DIR"), "/messages.rs"));
}

#[cfg(test)]
mod tests {
    use super::Language::*;
    #[test]
    fn regional_ui_languages_and_explicit_overrides() {
        for id in [0x0416, 0x0816] {
            assert_eq!(Auto.resolve(id), Portuguese);
        }
        for id in [0x040a, 0x080a, 0x0c0a] {
            assert_eq!(Auto.resolve(id), Spanish);
        }
        for id in [0x0409, 0x0411, 0] {
            assert_eq!(Auto.resolve(id), English);
        }
        assert_eq!(English.resolve(0x0416), English);
        assert_eq!(Spanish.resolve(0x0409), Spanish);
        assert_eq!(Portuguese.resolve(0x080a), Portuguese);
    }
}
