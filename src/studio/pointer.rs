//! No hooks or mouse capture. Sample only while a visible surface needs input.
use glifo::{desktop::Monitor, interaction::Point};
use windows_sys::Win32::{
    Foundation::{HWND, POINT},
    Graphics::Gdi::ScreenToClient,
    UI::{
        Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON},
        WindowsAndMessaging::*,
    },
};

#[derive(Default)]
pub(super) struct Pointer {
    held: bool,
    pub preview: Option<Point>,
    desktop: Option<(i32, i32)>,
    clicked: bool,
}

impl Pointer {
    pub fn poll(&mut self, hwnd: HWND, panel: &crate::panel::Panel) {
        self.preview = None;
        self.desktop = None;
        let mut pt = POINT::default();
        unsafe {
            let button = if GetSystemMetrics(SM_SWAPBUTTON) == 0 {
                VK_LBUTTON
            } else {
                VK_RBUTTON
            };
            let pressed = GetAsyncKeyState(button as i32) < 0;
            self.clicked = pressed && !self.held;
            self.held = pressed;
            if GetCursorPos(&mut pt) == 0 {
                return;
            }
            let root = GetAncestor(WindowFromPoint(pt), GA_ROOT);
            if root == hwnd {
                if ScreenToClient(hwnd, &mut pt) != 0 {
                    self.preview = panel.preview_point(pt.x, pt.y)
                }
                return;
            }
            let mut name = [0; 32];
            let len = GetClassNameW(root, name.as_mut_ptr(), name.len() as i32) as usize;
            if ["Progman", "WorkerW"]
                .iter()
                .any(|s| s.encode_utf16().eq(name[..len].iter().copied()))
            {
                self.desktop = Some((pt.x, pt.y));
            }
        }
    }
    pub fn local(&self, m: &Monitor) -> (Option<Point>, Option<Point>) {
        let Some((x, y)) = self.desktop else {
            return (None, None);
        };
        let (x, y) = (x - m.x, y - m.y);
        if !(0..m.width).contains(&x) || !(0..m.height).contains(&y) {
            return (None, None);
        }
        let p = (x as f32 / m.width as f32, y as f32 / m.height as f32);
        (Some(p), self.clicked.then_some(p))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn left_display_is_local_and_right_edge_is_exclusive() {
        let mut d = crate::studio::tests::two_displays();
        d.screens[1].monitor.x = -1920;
        let mut p = Pointer {
            desktop: Some((-960, 270)),
            clicked: true,
            ..Default::default()
        };
        let center = Some((0.5, 0.25));
        assert_eq!(p.local(&d.screens[1].monitor), (center, center));
        assert_eq!(p.local(&d.screens[0].monitor), (None, None));
        p.desktop = Some((0, 270));
        assert_eq!(p.local(&d.screens[1].monitor), (None, None));
    }
}
