//! Top-down 32-bit DIB selected into a private memory DC. GDI only reads it.
//! After every BitBlt, flush the thread's batch before CPU writes can resume.
use super::*;

pub(crate) struct Dib {
    pub(super) dc: HDC,
    previous: HGDIOBJ,
    bitmap: HBITMAP,
    ptr: *mut u32,
    len: usize,
}

impl Dib {
    pub fn new(width: usize, height: usize) -> Option<Self> {
        let len = width.checked_mul(height)?;
        if len == 0 || len > i32::MAX as usize / 4 {
            return None;
        }
        let info = bitmap_info(width as i32, height as i32);
        unsafe {
            let dc = CreateCompatibleDC(null_mut());
            if dc.is_null() {
                return None;
            }
            let mut bits = null_mut();
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if bitmap.is_null() {
                DeleteDC(dc);
                return None;
            }
            let previous = SelectObject(dc, bitmap);
            if previous.is_null() || bits.is_null() {
                DeleteDC(dc);
                DeleteObject(bitmap);
                return None;
            }
            let mut dib = Self {
                dc,
                bitmap,
                previous,
                ptr: bits.cast(),
                len,
            };
            // Initialize the entire allocation before exposing a reference.
            std::ptr::write_bytes(dib.ptr, 0, len);
            dib.as_mut().fill(crate::BLACK);
            Some(dib)
        }
    }
    pub fn as_slice(&self) -> &[u32] {
        // The bitmap stays selected and owned by self. 32 bpp has no row padding.
        unsafe { std::slice::from_raw_parts(self.ptr, self.len) }
    }
    pub fn as_mut(&mut self) -> &mut [u32] {
        unsafe { std::slice::from_raw_parts_mut(self.ptr, self.len) }
    }
}

impl Drop for Dib {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.previous);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}
