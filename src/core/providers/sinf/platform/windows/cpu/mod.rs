//! Native Windows CPU usage sampler.
//!
//! sinf's Windows CPU usage goes through PDH, whose first
//! `PdhAddEnglishCounterW` costs ~650 ms once per process. Windows samples
//! per-processor times with `NtQuerySystemInformation` instead (~0.1 ms);
//! sinf keeps providing CPU names and frequencies without touching PDH.

mod ffi;

use std::cell::RefCell;

use sinf::system::CpuRefreshKind;

use ffi::read_times;

/// sinf refreshes CPU names and frequencies only on Windows (no PDH usage).
pub fn cpu_refresh_kind() -> CpuRefreshKind {
    CpuRefreshKind::nothing().with_frequency()
}

/// `(IdleTime, KernelTime + UserTime)` per logical processor, 100 ns units.
type Times = Vec<(i64, i64)>;

/// Per-processor CPU usage sampler.
///
/// `new()` records the baseline, so the first `sample()` already reports the
/// usage over the interval since creation. An empty sample means the
/// processor times could not be read.
#[derive(Default)]
pub struct CpuUsage {
    prev: RefCell<Option<Times>>,
}

impl CpuUsage {
    pub fn new() -> Self {
        Self {
            prev: RefCell::new(read_times()),
        }
    }

    /// Per-core usage percentages (0..=100) since the previous sample.
    pub fn sample(&self) -> Vec<f64> {
        let Some(now) = read_times() else {
            return Vec::new();
        };
        let mut prev = self.prev.borrow_mut();
        let usage = match prev.as_deref() {
            Some(old) if old.len() == now.len() => now
                .iter()
                .zip(old)
                .map(|(&(idle, total), &(old_idle, old_total))| {
                    percent(
                        idle.saturating_sub(old_idle),
                        total.saturating_sub(old_total),
                    )
                })
                .collect(),
            _ => Vec::new(),
        };
        *prev = Some(now);
        usage
    }
}

fn percent(delta_idle: i64, delta_total: i64) -> f64 {
    if delta_total <= 0 {
        return 0.0;
    }
    let busy = (delta_total - delta_idle.max(0)).max(0) as f64;
    (busy / delta_total as f64 * 100.0).clamp(0.0, 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_bounds_and_zero_interval() {
        assert_eq!(percent(100, 100), 0.0);
        assert_eq!(percent(0, 100), 100.0);
        assert_eq!(percent(0, 0), 0.0);
        assert_eq!(percent(150, 100), 0.0);
    }

    #[test]
    fn sampler_reads_every_processor() {
        let sampler = CpuUsage::new();
        let baseline = read_times().expect("processor times");
        assert!(!baseline.is_empty());
        std::thread::sleep(std::time::Duration::from_millis(60));
        let usage = sampler.sample();
        assert_eq!(usage.len(), baseline.len());
        assert!(usage.iter().all(|value| (0.0..=100.0).contains(value)));
    }
}
