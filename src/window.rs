use crate::panel::{HEIGHT, Panel, WIDTH};
use crate::studio::Displays;
use glifo::i18n::t;
use glifo::{Frame, desktop::Monitor};
use std::ptr::{null, null_mut};
use windows_sys::{
    Win32::{
        Foundation::*,
        Graphics::{Dwm::*, Gdi::*},
        System::LibraryLoader::GetModuleHandleW,
        UI::{HiDpi::*, Shell::*, WindowsAndMessaging::*},
    },
    core::w,
};

#[cfg(not(test))]
use glifo::project::STUDIO_CLASS as CLASS;
// Keep automated window messages local to the hidden test instance.
#[cfg(test)]
const CLASS: *const u16 = w!("Glifo.Test.HiddenStudio");
pub const REOPEN: u32 = WM_APP + 1;
pub const CLOSE: u32 = WM_APP + 2;
pub const TRAY: u32 = WM_APP + 3;
const REFRESH: u32 = WM_APP + 4;
const SHELL_CALLBACK: u32 = WM_APP + 5;
const SHELL_RESTART: u32 = WM_APP + 6;
pub const DISPLAYS_CHANGED: u32 = WM_APP + 7;
static TASKBAR: std::sync::OnceLock<u32> = std::sync::OnceLock::new();

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_DISPLAYCHANGE | WM_DEVICECHANGE => {
                PostMessageW(hwnd, DISPLAYS_CHANGED, 0, 0);
                DefWindowProcW(hwnd, msg, wp, lp)
            }
            SHELL_CALLBACK => {
                PostMessageW(hwnd, TRAY, wp, lp);
                0
            }
            _ if msg != 0 && TASKBAR.get() == Some(&msg) => {
                PostMessageW(hwnd, SHELL_RESTART, 0, 0);
                0
            }
            WM_CLOSE => {
                PostMessageW(hwnd, CLOSE, 0, 0);
                0
            }
            WM_ERASEBKGND => 1,
            WM_PAINT => {
                ValidateRect(hwnd, null());
                PostMessageW(hwnd, REFRESH, 0, 0);
                0
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

pub fn message(text: &str) {
    let wide: Vec<_> = text.encode_utf16().chain([0]).collect();
    unsafe {
        MessageBoxW(
            null_mut(),
            wide.as_ptr(),
            w!("GL1F0"),
            MB_ICONWARNING | MB_OK,
        );
    }
}

fn logo() -> HICON {
    let mut pixels = [0xff17171bu32; 32 * 32];
    for (y, bits) in crate::panel::LOGO.iter().enumerate() {
        for x in 0..9 {
            if bits & (1 << x) != 0 {
                for j in 0..3 {
                    let base = (29 - y * 3 - j) * 32 + 3 + x * 3;
                    pixels[base..base + 3].fill(0xffff8955);
                }
            }
        }
    }
    unsafe {
        CreateIcon(
            GetModuleHandleW(null()),
            32,
            32,
            1,
            32,
            [0u8; 128].as_ptr(),
            pixels.as_ptr().cast(),
        )
    }
}

pub struct Window {
    pub hwnd: HWND,
    pub scale: f32,
    pub refresh: bool,
    pub tray_ready: bool,
    tray: NOTIFYICONDATAW,
    width: i32,
    height: i32,
    memory: HDC,
    bitmap: HBITMAP,
    previous: HGDIOBJ,
}

impl Window {
    pub fn open() -> Result<Option<Self>, &'static str> {
        unsafe {
            SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_SYSTEM_AWARE);
            let other = FindWindowW(CLASS, null());
            if !other.is_null() {
                PostMessageW(other, REOPEN, 0, 0);
                return Ok(None);
            }
            let instance = GetModuleHandleW(null());
            let icon = logo();
            let class = WNDCLASSW {
                lpfnWndProc: Some(proc),
                hInstance: instance,
                hIcon: icon,
                hCursor: LoadCursorW(null_mut(), IDC_ARROW),
                lpszClassName: CLASS,
                ..Default::default()
            };
            if RegisterClassW(&class) == 0 {
                return Err(t::registration_failed());
            }
            let mut work = RECT::default();
            SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut work as *mut RECT).cast(), 0);
            let scale = (GetDpiForSystem() as f32 / 96.)
                .min((work.right - work.left - 40) as f32 / WIDTH as f32)
                .min((work.bottom - work.top - 88) as f32 / HEIGHT as f32)
                .max(0.5);
            let width = (WIDTH as f32 * scale).round() as i32;
            let height = (HEIGHT as f32 * scale).round() as i32;
            let style = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
            let mut rect = RECT {
                right: width,
                bottom: height,
                ..Default::default()
            };
            AdjustWindowRect(&mut rect, style, 0);
            let (w, h) = (rect.right - rect.left, rect.bottom - rect.top);
            let hwnd = CreateWindowExW(
                0,
                CLASS,
                wide(t::window_title()).as_ptr(),
                style,
                (work.left + work.right - w) / 2,
                (work.top + work.bottom - h) / 2,
                w,
                h,
                null_mut(),
                null_mut(),
                instance,
                null(),
            );
            if hwnd.is_null() {
                return Err(t::window_failed());
            }
            DwmSetWindowAttribute(
                hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
                (&1i32 as *const i32).cast(),
                4,
            );
            let dc = GetDC(hwnd);
            let memory = CreateCompatibleDC(dc);
            let bitmap = CreateCompatibleBitmap(dc, width, height);
            ReleaseDC(hwnd, dc);
            if bitmap.is_null() || memory.is_null() {
                return Err(t::buffer_failed());
            }
            let previous = SelectObject(memory, bitmap);
            let mut tray = NOTIFYICONDATAW {
                cbSize: size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: hwnd,
                uID: 1,
                uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
                uCallbackMessage: SHELL_CALLBACK,
                hIcon: icon,
                ..Default::default()
            };
            for (unit, ch) in tray.szTip.iter_mut().zip(t::tray_title().encode_utf16()) {
                *unit = ch;
            }
            TASKBAR.get_or_init(|| RegisterWindowMessageW(w!("TaskbarCreated")));
            Ok(Some(Self {
                hwnd,
                scale,
                refresh: true,
                tray_ready: false,
                tray,
                width,
                height,
                memory,
                bitmap,
                previous,
            }))
        }
    }

    pub fn show(&mut self) {
        unsafe {
            ShowWindow(self.hwnd, SW_RESTORE);
            SetForegroundWindow(self.hwnd);
        }
        self.refresh = true;
    }

    pub fn hide(&self) {
        unsafe {
            ShowWindow(self.hwnd, SW_HIDE);
        }
    }
    pub fn visible(&self) -> bool {
        unsafe { IsWindowVisible(self.hwnd) != 0 && IsIconic(self.hwnd) == 0 }
    }

    pub fn on_monitor(&self, m: &Monitor) -> bool {
        unsafe {
            MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST)
                == MonitorFromPoint(POINT { x: m.x, y: m.y }, MONITOR_DEFAULTTONULL)
        }
    }

    pub fn set_tray(&mut self, active: bool) {
        if self.tray_ready == active {
            return;
        }
        unsafe {
            self.tray_ready =
                Shell_NotifyIconW(if active { NIM_ADD } else { NIM_DELETE }, &self.tray) != 0
                    && active;
        }
    }

    pub fn update_language(&mut self) {
        self.tray.szTip.fill(0);
        for (c, v) in self
            .tray
            .szTip
            .iter_mut()
            .zip(t::tray_title().encode_utf16())
        {
            *c = v;
        }
        unsafe {
            SetWindowTextW(self.hwnd, wide(t::window_title()).as_ptr());
            if self.tray_ready {
                Shell_NotifyIconW(NIM_MODIFY, &self.tray);
            }
        }
    }

    pub fn menu(&self, paused: bool) -> i32 {
        unsafe {
            let menu = CreatePopupMenu();
            AppendMenuW(menu, MF_STRING, 1, wide(t::open_app()).as_ptr());
            AppendMenuW(
                menu,
                MF_STRING,
                2,
                wide(if paused {
                    t::resume_all()
                } else {
                    t::pause_all()
                })
                .as_ptr(),
            );
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            AppendMenuW(menu, MF_STRING, 3, wide(t::exit_app()).as_ptr());
            let mut pt = POINT::default();
            GetCursorPos(&mut pt);
            SetForegroundWindow(self.hwnd);
            let cmd = TrackPopupMenu(
                menu,
                TPM_RETURNCMD | TPM_RIGHTBUTTON,
                pt.x,
                pt.y,
                0,
                self.hwnd,
                null(),
            );
            DestroyMenu(menu);
            PostMessageW(self.hwnd, WM_NULL, 0, 0);
            cmd
        }
    }

    pub fn paint(&mut self, panel: &mut Panel, frame: &Frame, displays: &Displays) {
        unsafe {
            let dc = GetDC(self.hwnd);
            if dc.is_null() {
                return;
            }
            if self.refresh {
                panel.draw(self.memory, frame, displays);
                BitBlt(
                    dc,
                    0,
                    0,
                    self.width,
                    self.height,
                    self.memory,
                    0,
                    0,
                    SRCCOPY,
                );
                self.refresh = false;
            } else {
                panel.preview(dc, frame);
                if let Some(editor) = &displays.editor {
                    panel.timeline(dc, editor);
                }
            }
            ReleaseDC(self.hwnd, dc);
        }
    }

    pub fn dispatch(&mut self, msg: &MSG) {
        if msg.message == REFRESH {
            self.refresh = true;
        } else if msg.message == SHELL_RESTART && self.tray_ready {
            self.tray_ready = false;
            self.set_tray(true);
            if !self.tray_ready {
                self.show();
            }
        } else {
            unsafe {
                TranslateMessage(msg);
                DispatchMessageW(msg);
            }
        }
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        self.set_tray(false);
        unsafe {
            SelectObject(self.memory, self.previous);
            DeleteObject(self.bitmap);
            DeleteDC(self.memory);
            DestroyWindow(self.hwnd);
            DestroyIcon(self.tray.hIcon);
        }
    }
}
