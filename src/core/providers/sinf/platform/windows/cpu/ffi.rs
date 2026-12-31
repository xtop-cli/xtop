//! `NtQuerySystemInformation(SystemProcessorPerformanceInformation)` FFI.
//!
//! `KernelTime` includes `IdleTime` on Windows, so total processor time is
//! `KernelTime + UserTime` and idle time is `IdleTime`. All values are in
//! 100 ns units.

use std::mem::size_of;

use windows_sys::Wdk::System::SystemInformation::{
    NtQuerySystemInformation, SystemProcessorPerformanceInformation,
};
use windows_sys::Win32::System::WindowsProgramming::SYSTEM_PROCESSOR_PERFORMANCE_INFORMATION;

pub(super) type Times = Vec<(i64, i64)>;

/// One `SYSTEM_PROCESSOR_PERFORMANCE_INFORMATION` per logical processor.
pub(super) fn read_times() -> Option<Times> {
    let entry = size_of::<SYSTEM_PROCESSOR_PERFORMANCE_INFORMATION>();
    let mut capacity = 64usize;
    for _ in 0..3 {
        let mut buffer = vec![SYSTEM_PROCESSOR_PERFORMANCE_INFORMATION::default(); capacity];
        let bytes = (buffer.len() * entry) as u32;
        let mut written = 0u32;
        let status = unsafe {
            NtQuerySystemInformation(
                SystemProcessorPerformanceInformation,
                buffer.as_mut_ptr().cast(),
                bytes,
                &mut written,
            )
        };
        if status >= 0 {
            let count = (written as usize / entry).min(buffer.len());
            return Some(
                buffer[..count]
                    .iter()
                    .map(|info| (info.IdleTime, info.KernelTime.saturating_add(info.UserTime)))
                    .collect(),
            );
        }
        let needed = (written as usize).div_ceil(entry);
        if needed <= capacity {
            return None;
        }
        capacity = needed;
    }
    None
}
