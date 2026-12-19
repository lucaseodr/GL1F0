//! Decode local videos with the Windows codecs, without installing FFmpeg.
use super::{Result, Source};
use image::RgbaImage;
use std::{os::windows::ffi::OsStrExt, path::Path};
use windows::{
    Win32::{Media::MediaFoundation::*, System::Com::*},
    core::PCWSTR,
};

struct Session;
impl Drop for Session {
    fn drop(&mut self) {
        unsafe {
            let _ = MFShutdown();
            CoUninitialize();
        }
    }
}

pub fn read(path: &Path) -> Result<Source> {
    let path: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    let mut source = Source::default();
    // The creator owns this thread's COM apartment. All COM objects are dropped
    // before the session guard shuts down Media Foundation.
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        if let Err(e) = MFStartup(MF_VERSION, MFSTARTUP_FULL) {
            CoUninitialize();
            return Err(e.into());
        }
        let _session = Session;
        let mut options = None;
        MFCreateAttributes(&mut options, 1)?;
        let options = options.unwrap();
        options.SetUINT32(&MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING, 1)?;
        let reader = MFCreateSourceReaderFromURL(PCWSTR(path.as_ptr()), &options)?;
        let video = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
        reader.SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, false)?;
        reader.SetStreamSelection(video, true)?;
        let format = MFCreateMediaType()?;
        format.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
        format.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)?;
        reader.SetCurrentMediaType(video, None, &format)?;
        let mut last = None;
        loop {
            let (mut flags, mut timestamp, mut sample) = (0, 0, None);
            reader.ReadSample(
                video,
                0,
                None,
                Some(&mut flags),
                Some(&mut timestamp),
                Some(&mut sample),
            )?;
            if flags & MF_SOURCE_READERF_ERROR.0 as u32 != 0 {
                return Err("Erro do decodificador de vídeo".into());
            }
            if let Some(sample) = sample {
                let time = timestamp / 10000;
                if let Some(previous) = last {
                    let elapsed: i64 = time - previous;
                    if elapsed > 0 {
                        source.frames.last_mut().unwrap().1 = elapsed.min(60000) as u32;
                    }
                }
                last = Some(time);
                let delay =
                    (sample.GetSampleDuration().unwrap_or(333333) / 10000).clamp(1, 60000) as u32;
                let current = reader.GetCurrentMediaType(video)?;
                let dimensions = current.GetUINT64(&MF_MT_FRAME_SIZE)?;
                let (w, h) = ((dimensions >> 32) as u32, dimensions as u32);
                if w == 0 || h == 0 || w > 8192 || h > 8192 || w as u64 * h as u64 > 33000000 {
                    return Err("Dimensões de vídeo inválidas".into());
                }
                let stride = current.GetUINT32(&MF_MT_DEFAULT_STRIDE).unwrap_or(w * 4) as i32;
                let pitch = stride.unsigned_abs() as usize;
                let buffer = sample.ConvertToContiguousBuffer()?;
                let (mut data, mut len) = (std::ptr::null_mut(), 0);
                buffer.Lock(&mut data, None, Some(&mut len))?;
                if data.is_null() || pitch < (w * 4) as usize || pitch * h as usize > len as usize {
                    buffer.Unlock()?;
                    return Err("Buffer de vídeo incompleto".into());
                }
                // Lock keeps the validated RGB32 memory live through the row copy.
                let bytes = std::slice::from_raw_parts(data, len as usize);
                let mut rgba = RgbaImage::new(w, h);
                for (y, row) in rgba.rows_mut().enumerate() {
                    let offset = if stride < 0 { h as usize - 1 - y } else { y };
                    for (pixel, bgr) in row.zip(bytes[offset * pitch..].as_chunks::<4>().0) {
                        *pixel = image::Rgba([bgr[2], bgr[1], bgr[0], 255]);
                    }
                }
                buffer.Unlock()?;
                source.add(rgba, delay)?;
            }
            if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
                break;
            }
        }
    }
    Ok(source)
}
