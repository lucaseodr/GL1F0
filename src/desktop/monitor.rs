//! Desktop coordinates are signed: a secondary monitor may be left of or above (0,0).
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Monitor {
    pub key: String,
    pub number: usize,
    pub primary: bool,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

fn decode(buf: &[u16]) -> String {
    String::from_utf16_lossy(&buf[..buf.iter().position(|c| *c == 0).unwrap_or(buf.len())])
}

unsafe extern "system" fn collect(handle: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> i32 {
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    unsafe {
        if GetMonitorInfoW(handle, (&raw mut info).cast()) == 0 {
            return 1;
        }
        let r = info.monitorInfo.rcMonitor;
        if r.right <= r.left || r.bottom <= r.top {
            return 1;
        }
        let display = decode(&info.szDevice);
        let mut key = display.clone();
        let mut device = DISPLAY_DEVICEW {
            cb: size_of::<DISPLAY_DEVICEW>() as u32,
            ..Default::default()
        };
        let mut index = 0;
        while EnumDisplayDevicesW(
            info.szDevice.as_ptr(),
            index,
            &mut device,
            EDD_GET_DEVICE_INTERFACE_NAME,
        ) != 0
        {
            if device.StateFlags & DISPLAY_DEVICE_ACTIVE != 0 && device.DeviceID[0] != 0 {
                key = decode(&device.DeviceID);
                break;
            }
            index += 1;
        }
        // EnumDisplayMonitors calls us synchronously with the caller's local vector.
        let screens = &mut *(data as *mut Vec<Monitor>);
        screens.push(Monitor {
            number: display
                .trim_start_matches(|c: char| !c.is_ascii_digit())
                .parse()
                .unwrap_or(screens.len() + 1),
            key,
            primary: info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0,
            x: r.left,
            y: r.top,
            width: r.right - r.left,
            height: r.bottom - r.top,
        });
    }
    1
}

pub fn monitors() -> Vec<Monitor> {
    let mut screens = Vec::<Monitor>::new();
    unsafe {
        EnumDisplayMonitors(
            null_mut(),
            null(),
            Some(collect),
            (&mut screens as *mut Vec<Monitor>) as LPARAM,
        );
    }
    screens.sort_by_key(|m| (!m.primary, m.x, m.y, m.number));
    screens
}

#[derive(Default)]
pub struct Foreground {
    rect: RECT,
    maximized_on: Option<(i32, i32)>,
}

impl Foreground {
    /// Area of the foreground window inside this output, in percent.
    pub fn coverage(&self, m: &Monitor) -> u32 {
        if self.covers(m) {
            return 100;
        }
        let r = self.rect;
        let width = (r.right.min(m.x + m.width) - r.left.max(m.x)).max(0);
        let height = (r.bottom.min(m.y + m.height) - r.top.max(m.y)).max(0);
        (100 * width as i64 * height as i64 / (m.width as i64 * m.height as i64).max(1)) as u32
    }

    pub fn covers(&self, m: &Monitor) -> bool {
        let r = self.rect;
        (r.left <= m.x && r.top <= m.y && r.right >= m.x + m.width && r.bottom >= m.y + m.height)
            || self.maximized_on == Some((m.x, m.y))
    }
}

pub fn foreground() -> Foreground {
    unsafe {
        let hwnd = GetForegroundWindow();
        let mut state = Foreground::default();
        if hwnd.is_null() || hwnd == GetShellWindow() || IsIconic(hwnd) != 0 {
            return state;
        }
        let mut name = [0u16; 64];
        GetClassNameW(hwnd, name.as_mut_ptr(), name.len() as i32);
        if matches!(
            decode(&name).as_str(),
            "Progman" | "WorkerW" | "Shell_TrayWnd"
        ) {
            return state;
        }
        if GetWindowRect(hwnd, &mut state.rect) != 0 && IsZoomed(hwnd) != 0 {
            let mut info = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            if GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONULL), &mut info) != 0 {
                state.maximized_on = Some((info.rcMonitor.left, info.rcMonitor.top));
            }
        }
        state
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn coverage_is_per_monitor_even_at_negative_coordinates() {
        let left = Monitor {
            key: "left".into(),
            number: 2,
            primary: false,
            x: -1920,
            y: -80,
            width: 1920,
            height: 1080,
        };
        let right = Monitor {
            key: "right".into(),
            number: 1,
            primary: true,
            x: 0,
            y: 0,
            ..left.clone()
        };
        let mut window = Foreground {
            rect: RECT {
                left: -1920,
                top: -80,
                right: 0,
                bottom: 1000,
            },
            maximized_on: None,
        };
        assert!(window.covers(&left));
        assert!(!window.covers(&right));
        window.rect.right = -480;
        assert_eq!(window.coverage(&left), 75);
        assert_eq!(window.coverage(&right), 0);
        window.rect.right = 960;
        window.rect.bottom = 1080;
        assert_eq!(window.coverage(&right), 50);
        assert_eq!(window.coverage(&left), 100);
        window.rect = RECT::default();
        window.maximized_on = Some((0, 0));
        assert!(window.covers(&right));
        assert!(!window.covers(&left));
    }
}
