//! Own only our child window. Never hide, move or destroy an Explorer window.
use crate::Frame;
mod damage;
mod dib;
mod gpu;
mod monitor;
mod output;
pub(crate) use damage::Damage;
pub use damage::present_dc;
pub(crate) use dib::Dib;
pub use monitor::{Foreground, Monitor, foreground, monitors};
pub use output::Output;
use std::ptr::{null, null_mut};
use windows_sys::{
    Win32::{
        Foundation::*, Graphics::Gdi::*, System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::*,
    },
    core::w,
};

const CLASS: *const u16 = w!("Glifo.Surface");

struct Host {
    parent: HWND,
    icons: HWND,
}

unsafe extern "system" fn find_legacy(hwnd: HWND, param: LPARAM) -> i32 {
    unsafe {
        if !FindWindowExW(hwnd, null_mut(), w!("SHELLDLL_DefView"), null()).is_null() {
            let worker = FindWindowExW(null_mut(), hwnd, w!("WorkerW"), null());
            if !worker.is_null() {
                // The output lives on host()'s stack for the synchronous enumeration.
                *(param as *mut HWND) = worker;
                return 0;
            }
        }
        1
    }
}

fn host(request_layer: bool) -> Option<Host> {
    unsafe {
        let progman = FindWindowW(w!("Progman"), null());
        if progman.is_null() {
            return None;
        }
        // Undocumented shell message. Only request a wallpaper layer on explicit Apply.
        if request_layer {
            SendMessageTimeoutW(progman, 0x052c, 0xd, 1, SMTO_ABORTIFHUNG, 1000, null_mut());
        }
        let icons = FindWindowExW(progman, null_mut(), w!("SHELLDLL_DefView"), null());
        if GetWindowLongW(progman, GWL_EXSTYLE) as u32 & WS_EX_NOREDIRECTIONBITMAP != 0 {
            // Raised desktop on newer Windows 11 builds.
            return (!icons.is_null()).then_some(Host {
                parent: progman,
                icons,
            });
        }
        let mut worker: HWND = null_mut();
        EnumWindows(Some(find_legacy), (&mut worker as *mut HWND) as isize);
        (!worker.is_null()).then_some(Host {
            parent: worker,
            icons: null_mut(),
        })
    }
}

pub struct Surface {
    hwnd: HWND,
    monitor: Monitor,
    gpu: Option<gpu::Output>,
}

unsafe extern "system" fn surface_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        if msg == WM_PAINT {
            // No Rust references in the window procedure. Redraw from the retained
            // frame in the main loop, including during a manual pause.
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 1);
            ValidateRect(hwnd, null());
            return 0;
        }
        DefWindowProcW(hwnd, msg, wp, lp)
    }
}

impl Surface {
    pub fn on(monitor: &Monitor) -> Result<Self, &'static str> {
        let host = host(true).ok_or(
            "O Explorer não disponibilizou a camada de fundo. Verifique se há outro wallpaper ativo.",
        )?;
        Self::attach(&host, monitor, true)
    }

    fn attach(host: &Host, monitor: &Monitor, visible: bool) -> Result<Self, &'static str> {
        let (width, height) = (monitor.width, monitor.height);
        unsafe {
            let instance = GetModuleHandleW(null());
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: Some(surface_proc),
                hInstance: instance,
                lpszClassName: CLASS,
                ..Default::default()
            });
            let mut pt = POINT {
                x: monitor.x,
                y: monitor.y,
            };
            MapWindowPoints(null_mut(), host.parent, &mut pt, 1);
            let raised = !host.icons.is_null();
            let style = WS_EX_NOACTIVATE
                | WS_EX_TOOLWINDOW
                | WS_EX_TRANSPARENT
                | if raised { WS_EX_LAYERED } else { 0 };
            let hwnd = CreateWindowExW(
                style,
                CLASS,
                w!("GL1F0"),
                WS_CHILD | WS_CLIPSIBLINGS,
                pt.x,
                pt.y,
                width,
                height,
                host.parent,
                null_mut(),
                instance,
                null(),
            );
            if hwnd.is_null() {
                #[cfg(test)]
                eprintln!("{}", std::io::Error::last_os_error());
                return Err("Não foi possível criar a superfície no Explorer.");
            }
            let surface = Self {
                hwnd,
                monitor: monitor.clone(),
                gpu: if std::env::var_os("GLIFO_GDI").is_none() {
                    gpu::Output::new(hwnd, width, height).ok()
                } else {
                    None
                },
            };
            if (raised && SetLayeredWindowAttributes(hwnd, 0, 255, LWA_ALPHA) == 0)
                || SetWindowPos(
                    hwnd,
                    host.icons,
                    pt.x,
                    pt.y,
                    width,
                    height,
                    SWP_NOACTIVATE | if visible { SWP_SHOWWINDOW } else { 0 },
                ) == 0
            {
                return Err("Não foi possível posicionar a cena atrás dos ícones.");
            }
            Ok(surface)
        }
    }

    pub fn valid(&self) -> bool {
        unsafe { IsWindow(self.hwnd) != 0 }
    }

    pub fn monitor(&self) -> &Monitor {
        &self.monitor
    }

    pub fn needs_paint(&self) -> bool {
        unsafe { GetWindowLongPtrW(self.hwnd, GWLP_USERDATA) != 0 }
    }

    pub fn frame(&self, pitch: usize) -> Frame {
        let (w, h) = (self.monitor.width as usize, self.monitor.height as usize);
        if self.gpu.is_some() {
            Frame::for_grid(w, h, pitch)
        } else {
            Frame::for_desktop(w, h, pitch)
        }
    }

    pub fn present(&mut self, frame: &mut Frame) {
        if let Some(output) = &mut self.gpu {
            if output.present(frame).is_ok() {
                unsafe {
                    SetWindowLongPtrW(self.hwnd, GWLP_USERDATA, 0);
                }
                return;
            }
            self.gpu = None;
            frame.rasterize();
        }
        unsafe {
            let dc = GetDC(self.hwnd);
            if !dc.is_null() {
                let refresh = self.needs_paint();
                if refresh {
                    SetWindowLongPtrW(self.hwnd, GWLP_USERDATA, 0);
                }
                if present_dc(dc, frame, refresh).is_none() {
                    SetWindowLongPtrW(self.hwnd, GWLP_USERDATA, 1);
                }
                ReleaseDC(self.hwnd, dc);
            }
        }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        self.gpu = None;
        unsafe {
            DestroyWindow(self.hwnd);
        }
    }
}

/// Copy a top-down XRGB frame, optionally scaling it for the studio.
///
/// # Safety
/// The caller must supply a live device context on the current thread.
pub unsafe fn blit(dc: HDC, x: i32, y: i32, w: i32, h: i32, frame: &Frame) -> bool {
    if frame.width > i32::MAX as usize
        || frame.height > i32::MAX as usize
        || frame.width.checked_mul(frame.height) != Some(frame.pixels().len())
    {
        return false;
    }
    let (fw, fh) = (frame.width as i32, frame.height as i32);
    let info = bitmap_info(fw, fh);
    unsafe {
        StretchDIBits(
            dc,
            x,
            y,
            w,
            h,
            0,
            0,
            fw,
            fh,
            frame.pixels().as_ptr().cast(),
            &info,
            DIB_RGB_COLORS,
            SRCCOPY,
        ) > 0
    }
}

fn bitmap_info(w: i32, h: i32) -> BITMAPINFO {
    BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..Default::default()
        },
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires an interactive Windows session with an existing wallpaper layer"]
    fn hidden_explorer_surface() {
        unsafe {
            use windows_sys::Win32::UI::HiDpi::*;
            SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_SYSTEM_AWARE);
        }
        let host = host(false).expect("no existing wallpaper layer");
        let screens = monitors();
        assert!(!screens.is_empty());
        let mut surfaces = Vec::new();
        for screen in &screens {
            let mut surface = Surface::attach(&host, screen, false).unwrap();
            let mut frame = surface.frame(6);
            crate::scenes::Scene::Iris.render(&mut frame, 0.);
            surface.present(&mut frame);
            println!("DirectComposition: {}", surface.gpu.is_some());
            let hwnd = surface.hwnd;
            assert!(surface.valid());
            unsafe {
                assert_eq!(IsWindowVisible(hwnd), 0);
                assert_eq!(GetParent(hwnd), host.parent);
                if !host.icons.is_null() {
                    assert_eq!(GetWindow(hwnd, GW_HWNDPREV), host.icons);
                }
                let mut rect = RECT::default();
                assert_ne!(GetWindowRect(hwnd, &mut rect), 0);
                assert_eq!(
                    (
                        rect.left,
                        rect.top,
                        rect.right - rect.left,
                        rect.bottom - rect.top
                    ),
                    (screen.x, screen.y, screen.width, screen.height)
                );
                println!(
                    "Tela {} principal={} {}x{} em ({},{})",
                    screen.number, screen.primary, screen.width, screen.height, screen.x, screen.y
                );
                surfaces.push(surface);
            }
        }
        for surface in surfaces {
            let hwnd = surface.hwnd;
            drop(surface);
            assert_eq!(unsafe { IsWindow(hwnd) }, 0);
        }
    }
}
