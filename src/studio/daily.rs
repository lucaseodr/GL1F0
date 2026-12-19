use glifo::i18n::{Language, t};
use serde::{Deserialize, Serialize};
use std::{fs, io, os::windows::ffi::OsStrExt, path::PathBuf, ptr::null_mut};
use windows_sys::{
    Win32::{
        Foundation::HWND,
        System::Registry::*,
        UI::{
            Input::KeyboardAndMouse::*,
            Shell::{QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState},
        },
    },
    core::w,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionKey {
    Login,
    Restore,
    Adaptive,
    Games,
    Hotkeys,
    Language(Language),
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Daily {
    #[serde(skip)]
    pub login: bool,
    pub language: Language,
    pub restore: bool,
    pub adaptive: bool,
    pub games: bool,
    pub hotkeys: bool,
    pub monitors: Vec<String>,
}
impl Default for Daily {
    fn default() -> Self {
        Self {
            login: false,
            language: Language::Auto,
            restore: false,
            adaptive: true,
            games: false,
            hotkeys: false,
            monitors: vec![],
        }
    }
}

impl Daily {
    pub(super) fn path() -> io::Result<PathBuf> {
        Ok(
            glifo::storage::preferences()?.join(if cfg!(feature = "lab") {
                "studio-daily.json"
            } else {
                "daily.json"
            }),
        )
    }
    pub fn load() -> Self {
        let mut data: Self = Self::path()
            .ok()
            .and_then(|p| fs::read(p).ok())
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        data.login = login_enabled();
        data
    }
    pub fn save(&self) -> io::Result<()> {
        let path = Self::path()?;
        fs::create_dir_all(path.parent().unwrap())?;
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        fs::rename(tmp, path)
    }
    pub fn remember(&mut self, key: &str, attached: bool) {
        self.monitors.retain(|s| s != key);
        if attached {
            self.monitors.push(key.to_owned())
        }
    }
    pub fn toggle(&mut self, key: OptionKey, hwnd: HWND) -> io::Result<()> {
        let mut next = self.clone();
        match key {
            OptionKey::Login => {
                set_login(!self.login)?;
                self.login = !self.login;
                return Ok(());
            }
            OptionKey::Language(lang) => next.language = lang,
            OptionKey::Restore => next.restore = !self.restore,
            OptionKey::Adaptive => next.adaptive = !self.adaptive,
            OptionKey::Games => next.games = !self.games,
            OptionKey::Hotkeys => {
                next.hotkeys = !self.hotkeys;
                if next.hotkeys {
                    register(hwnd)?
                }
            }
        }
        if let Err(e) = next.save() {
            if next.hotkeys && !self.hotkeys {
                unregister(hwnd)
            }
            return Err(e);
        }
        if self.hotkeys && !next.hotkeys {
            unregister(hwnd)
        }
        *self = next;
        Ok(())
    }
}

const RUN: *const u16 = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const VALUE: *const u16 = if cfg!(feature = "lab") {
    w!("GL1F0Studio")
} else {
    w!("GL1F0")
};

fn command() -> io::Result<Vec<u16>> {
    let exe = std::env::current_exe()?;
    let value: Vec<_> = std::iter::once(34)
        .chain(exe.as_os_str().encode_wide())
        .chain("\" --login".encode_utf16())
        .chain([0])
        .collect();
    if value.len() > 260 {
        return Err(io::Error::other(t::shorter_path()));
    }
    Ok(value)
}
fn login_enabled() -> bool {
    let mut buf = [0u16; 260];
    let mut size = size_of_val(&buf) as u32;
    let result = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            RUN,
            VALUE,
            RRF_RT_REG_SZ,
            null_mut(),
            buf.as_mut_ptr().cast(),
            &mut size,
        )
    };
    result == 0 && command().is_ok_and(|value| value == buf[..size as usize / 2])
}
fn set_login(enabled: bool) -> io::Result<()> {
    let result = if enabled {
        let cmd = command()?;
        unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                RUN,
                VALUE,
                REG_SZ,
                cmd.as_ptr().cast(),
                (cmd.len() * 2) as u32,
            )
        }
    } else if login_enabled() {
        unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, VALUE) }
    } else {
        return Ok(());
    };
    if result == 0 {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(result as i32))
    }
}

pub const PAUSE: i32 = 41;
pub const PANEL: i32 = 42;
pub fn register(hwnd: HWND) -> io::Result<()> {
    for (id, key) in [(PAUSE, VK_F9), (PANEL, VK_F10)] {
        if unsafe { RegisterHotKey(hwnd, id, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, key as u32) }
            == 0
        {
            if id == PANEL {
                unsafe {
                    UnregisterHotKey(hwnd, PAUSE);
                }
            }
            return Err(io::Error::other(t::keys_busy()));
        }
    }
    Ok(())
}
pub fn unregister(hwnd: HWND) {
    unsafe {
        UnregisterHotKey(hwnd, PAUSE);
        UnregisterHotKey(hwnd, PANEL);
    }
}
pub fn fullscreen_game() -> bool {
    let mut state = 0;
    unsafe {
        SHQueryUserNotificationState(&mut state) >= 0 && state == QUNS_RUNNING_D3D_FULL_SCREEN
    }
}

#[test]
fn opt_in_and_monitor_removal_survive_reload() {
    let mut prefs = Daily::default();
    assert!(!prefs.login && !prefs.restore && !prefs.hotkeys);
    prefs.remember("a", true);
    prefs.remember("b", true);
    prefs.remember("a", false);
    prefs.language = Language::Spanish;
    prefs.login = true;
    prefs.restore = true;
    let read: Daily = serde_json::from_slice(&serde_json::to_vec(&prefs).unwrap()).unwrap();
    assert_eq!(read.monitors, ["b"]);
    assert!(read.restore && !read.login);
    assert_eq!(read.language, Language::Spanish);
}

#[test]
fn existing_preferences_keep_data_without_a_known_language() {
    for json in [r#"{"restore":true}"#, r#"{"restore":true,"language":"de"}"#] {
        let p: Daily = serde_json::from_str(json).unwrap();
        assert!(p.restore);
        assert_eq!(p.language, Language::Auto);
    }
}
