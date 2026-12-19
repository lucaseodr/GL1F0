//! User-enabled WASAPI render loopback, read on the UI thread at frame cadence.
use super::analyzer::Analyzer;
use std::{ptr::null_mut, time::Instant};
use windows::{
    Win32::{Media::Audio::*, System::Com::*},
    core::Result,
};

struct Apartment;
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() }
    }
}
pub(super) struct Output {
    capture: IAudioCaptureClient,
    client: IAudioClient,
    analyzer: Analyzer,
    stride: usize,
    channels: usize,
    last: Option<Instant>,
    levels: [f32; 32],
    // COM interfaces must be released before balancing CoInitializeEx.
    _apartment: Apartment,
}

impl Output {
    pub fn open() -> Result<Self> {
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
            let apartment = Apartment;
            let devices: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let endpoint = devices.GetDefaultAudioEndpoint(eRender, eMultimedia)?;
            let client: IAudioClient = endpoint.Activate(CLSCTX_ALL, None)?;
            let format = client.GetMixFormat()?;
            let info = *format;
            let tag = if info.wFormatTag == 0xfffe && info.cbSize >= 22 {
                let sub = (*format.cast::<WAVEFORMATEXTENSIBLE>()).SubFormat;
                match sub.to_u128() {
                    0x00000003_0000_0010_8000_00aa00389b71 => 3,
                    0x00000001_0000_0010_8000_00aa00389b71 => 1,
                    _ => 0,
                }
            } else {
                info.wFormatTag
            };
            let stride = usize::from(info.nBlockAlign);
            let channels = usize::from(info.nChannels);
            let supported = matches!((tag, info.wBitsPerSample), (3, 32) | (1, 16))
                && channels > 0
                && stride == channels * usize::from(info.wBitsPerSample) / 8
                && info.nSamplesPerSec > 0;
            let init = if supported {
                client.Initialize(
                    AUDCLNT_SHAREMODE_SHARED,
                    AUDCLNT_STREAMFLAGS_LOOPBACK,
                    2_000_000,
                    0,
                    format,
                    None,
                )
            } else {
                Err(AUDCLNT_E_UNSUPPORTED_FORMAT.into())
            };
            CoTaskMemFree(Some(format.cast()));
            init?;
            let capture = client.GetService()?;
            client.Start()?;
            Ok(Self {
                client,
                capture,
                analyzer: Analyzer::new(info.nSamplesPerSec),
                stride,
                channels,
                last: None,
                levels: [0.; 32],
                _apartment: apartment,
            })
        }
    }

    pub fn sample(&mut self, now: Instant) -> Result<[f32; 32]> {
        let dt = self.last.map_or(1., |t| (now - t).as_secs_f32());
        if dt < 0.015 {
            return Ok(self.levels);
        }
        self.last = Some(now);
        let mut signal = false;
        // Limit draining even if the audio device is producing new packets.
        for _ in 0..64 {
            unsafe {
                if self.capture.GetNextPacketSize()? == 0 {
                    break;
                }
                let (mut data, mut count, mut flags) = (null_mut(), 0, 0);
                self.capture
                    .GetBuffer(&mut data, &mut count, &mut flags, None, None)?;
                if count == 0 {
                    break;
                }
                if flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || data.is_null() {
                    for _ in 0..count.min(1024) {
                        self.analyzer.push(0.)
                    }
                } else {
                    // WASAPI owns count interleaved frames until ReleaseBuffer.
                    let bytes = std::slice::from_raw_parts(data, self.stride * count as usize);
                    for frame in bytes.chunks_exact(self.stride).rev().take(1024).rev() {
                        self.analyzer.push(mono(frame, self.channels))
                    }
                    signal = true;
                }
                self.capture.ReleaseBuffer(count)?;
            }
        }
        self.levels = self.analyzer.levels(signal, dt);
        Ok(self.levels)
    }
}
impl Drop for Output {
    fn drop(&mut self) {
        unsafe {
            let _ = self.client.Stop();
        }
    }
}
fn mono(frame: &[u8], channels: usize) -> f32 {
    let sum = if frame.len() == channels * 4 {
        frame
            .as_chunks::<4>()
            .0
            .iter()
            .map(|b| f32::from_le_bytes(*b))
            .sum::<f32>()
    } else {
        frame
            .as_chunks::<2>()
            .0
            .iter()
            .map(|b| i16::from_le_bytes(*b) as f32 / 32768.)
            .sum::<f32>()
    };
    sum / channels as f32
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decodes_stereo_and_pcm() {
        let stereo = [0.75f32.to_le_bytes(), 0.25f32.to_le_bytes()].concat();
        assert_eq!(mono(&stereo, 2), 0.5);
        assert_eq!(mono(&(-16384i16).to_le_bytes(), 1), -0.5);
    }
}
