//! Shared system counters. Only the optional GPU query needs a worker.
use crate::{interaction::Readings, settings::Interaction};
use std::{
    ptr::{null, null_mut},
    sync::mpsc,
    time::{Duration, Instant},
};
use windows_sys::{
    Win32::{
        Foundation::{FILETIME, SYSTEMTIME},
        System::{Performance::*, SystemInformation::*, Threading::GetSystemTimes},
    },
    core::w,
};

#[derive(Default)]
pub struct Meters {
    previous: Option<(u64, u64)>,
    last: Option<Instant>,
    enabled: Interaction,
    values: Readings,
    gpu: Option<Gpu>,
}

fn times() -> Option<(u64, u64)> {
    let mut idle = FILETIME::default();
    let mut kernel = idle;
    let mut user = idle;
    let ticks = |t: FILETIME| (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime);
    (unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) } != 0)
        .then(|| (ticks(idle), ticks(kernel) + ticks(user)))
}
fn usage(before: (u64, u64), now: (u64, u64)) -> Option<u8> {
    let total = now.1.checked_sub(before.1)?;
    let idle = now.0.checked_sub(before.0)?;
    (total > 0).then(|| ((total.saturating_sub(idle) * 100 + total / 2) / total) as u8)
}

impl Meters {
    pub fn sample(&mut self, now: Instant, active: Interaction) -> Readings {
        if !active.indicators() {
            if self.last.is_some() {
                *self = Self::default()
            }
            return Readings::default();
        }
        if self.enabled == active
            && self
                .last
                .is_some_and(|t| now.duration_since(t) < Duration::from_secs(1))
        {
            return self.values;
        }
        self.enabled = active;
        self.last = Some(now);
        let mut out = Readings::default();
        if active.clock {
            let mut t = SYSTEMTIME::default();
            unsafe { GetLocalTime(&mut t) };
            out.hour = t.wHour as u8;
            out.minute = t.wMinute as u8;
        }
        if active.cpu {
            if let Some(current) = times() {
                out.cpu = self
                    .previous
                    .replace(current)
                    .and_then(|prev| usage(prev, current))
            }
        } else {
            self.previous = None
        }
        if active.ram {
            let mut m = MEMORYSTATUSEX {
                dwLength: size_of::<MEMORYSTATUSEX>() as u32,
                ..Default::default()
            };
            if unsafe { GlobalMemoryStatusEx(&mut m) } != 0 {
                out.ram = Some(m.dwMemoryLoad.min(100) as u8)
            }
        }
        if active.gpu {
            let gpu = self.gpu.get_or_insert_with(Gpu::start);
            out.gpu = gpu.value.try_iter().last().unwrap_or(self.values.gpu);
        } else {
            self.gpu = None
        }
        self.values = out;
        out
    }
}

struct Gpu {
    _stop: mpsc::Sender<()>,
    value: mpsc::Receiver<Option<u8>>,
}
impl Gpu {
    fn start() -> Self {
        let (stop, rx) = mpsc::channel();
        let (tx, value) = mpsc::sync_channel(1);
        // Dropping the last sender wakes the worker, including during auto-pause.
        let _ = std::thread::Builder::new()
            .name("GPU".into())
            .spawn(move || {
                let Some(mut query) = Query::new() else {
                    return;
                };
                while let Err(mpsc::RecvTimeoutError::Timeout) =
                    rx.recv_timeout(Duration::from_secs(1))
                {
                    let _ = tx.try_send(query.read());
                }
            });
        Self { _stop: stop, value }
    }
}
struct Query {
    handle: PDH_HQUERY,
    counter: PDH_HCOUNTER,
    buffer: Vec<u64>,
    engines: std::collections::HashMap<Vec<u16>, f64>,
}
impl Drop for Query {
    fn drop(&mut self) {
        unsafe {
            PdhCloseQuery(self.handle);
        }
    }
}
fn engine(name: &[u16]) -> Option<&[u16]> {
    // pid_N_luid_X_Y_phys_I_eng_J_engtype_TYPE. Sum processes on the same
    // adapter/engine. Independent engines may run concurrently.
    let end = name.iter().position(|&ch| ch == 0)?;
    let mut fields = name[..end].splitn(3, |&ch| ch == 95);
    fields.nth(2)
}
impl Query {
    fn new() -> Option<Self> {
        let mut handle = null_mut();
        unsafe {
            if PdhOpenQueryW(null(), 0, &mut handle) != 0 {
                return None;
            }
            let mut q = Self {
                handle,
                counter: null_mut(),
                buffer: Vec::new(),
                engines: Default::default(),
            };
            if PdhAddEnglishCounterW(
                handle,
                w!(r"\GPU Engine(*)\Utilization Percentage"),
                0,
                &mut q.counter,
            ) != 0
            {
                return None;
            }
            PdhCollectQueryData(handle);
            Some(q)
        }
    }
    fn read(&mut self) -> Option<u8> {
        unsafe {
            if PdhCollectQueryData(self.handle) != 0 {
                return None;
            }
            let (mut bytes, mut count) = (0, 0);
            if PdhGetFormattedCounterArrayW(
                self.counter,
                PDH_FMT_DOUBLE,
                &mut bytes,
                &mut count,
                null_mut(),
            ) != PDH_MORE_DATA
                || bytes > 8 * 1024 * 1024
            {
                return None;
            }
            self.buffer.resize((bytes as usize).div_ceil(8), 0);
            let base = self
                .buffer
                .as_mut_ptr()
                .cast::<PDH_FMT_COUNTERVALUE_ITEM_W>();
            if PdhGetFormattedCounterArrayW(
                self.counter,
                PDH_FMT_DOUBLE,
                &mut bytes,
                &mut count,
                base,
            ) != 0
            {
                return None;
            }
            let len = self.buffer.len() * 8;
            if count as usize > len / size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>() {
                return None;
            }
            for total in self.engines.values_mut() {
                *total = 0.;
            }
            let mut found = false;
            for item in std::slice::from_raw_parts(base, count as usize) {
                if item.FmtValue.CStatus > PDH_CSTATUS_NEW_DATA {
                    continue;
                }
                let offset = (item.szName as usize).wrapping_sub(base as usize);
                if offset >= len || !offset.is_multiple_of(2) {
                    continue;
                }
                let name = std::slice::from_raw_parts(item.szName, (len - offset) / 2);
                let Some(key) = engine(name) else { continue };
                let v = item.FmtValue.Anonymous.doubleValue;
                if !v.is_finite() {
                    continue;
                }
                found = true;
                if v > 0. {
                    if let Some(sum) = self.engines.get_mut(key) {
                        *sum += v
                    } else {
                        self.engines.insert(key.to_vec(), v);
                    }
                }
            }
            found.then(|| {
                self.engines
                    .values()
                    .copied()
                    .fold(0., f64::max)
                    .round()
                    .min(100.) as u8
            })
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn readings_are_shared_and_release_on_idle() {
        assert_eq!(usage((100, 200), (130, 300)), Some(70));
        assert_eq!(usage((0, 0), (0, 0)), None);
        let mut m = Meters::default();
        let active = Interaction {
            cpu: true,
            ram: true,
            clock: true,
            ..Default::default()
        };
        let now = Instant::now();
        let first = m.sample(now, active);
        assert!(first.ram.is_some_and(|n| n <= 100));
        assert!(first.hour < 24 && first.minute < 60);
        assert_eq!(m.sample(now + Duration::from_millis(100), active), first);
        assert_eq!(m.sample(now, Interaction::default()), Readings::default());
        assert!(m.last.is_none() && m.previous.is_none() && m.gpu.is_none());
    }
    #[test]
    #[ignore = "requires Windows GPU performance counters"]
    fn sample_real_gpu() {
        let mut q = Query::new().unwrap();
        std::thread::sleep(Duration::from_millis(1100));
        let v = q.read();
        println!("GPU {v:?}");
        assert!(v.is_some_and(|n| n <= 100))
    }
}
