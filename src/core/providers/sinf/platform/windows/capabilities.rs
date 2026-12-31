//! Windows capability values: unavailable fields stay marked unavailable
//! instead of being presented as readings.

use std::time::Duration;

use xtop_addon_api::model::LoadAvg;

/// `sinf::Process::open_files_list` walks the system handle table per call;
/// snapshot assembly skips it on Windows.
pub fn open_files_supported() -> bool {
    false
}

/// `sinf` cannot read Windows process states and reports `Run` for all.
pub fn process_state_supported() -> bool {
    false
}

/// `sinf::Process::tasks` walks every system thread per PID on Windows; the
/// thread count comes from the single process snapshot entry instead.
pub fn thread_count(process: &sinf::system::Process) -> u64 {
    process.thread_count().map(u64::from).unwrap_or(0)
}

/// A zero start time means `sinf` could not open the process; its age would
/// otherwise be now minus zero.
pub fn run_time(now: u64, start_time: u64) -> u64 {
    if start_time == 0 {
        0
    } else {
        now.saturating_sub(start_time)
    }
}

/// Windows CPU initialization (PDH counters) already outlasts the warm-up and
/// collects the first sample, so the full warm-up is waited after it.
pub fn cpu_warmup_settle(_init_elapsed: Duration, warmup: Duration) -> Duration {
    warmup
}

/// Windows has no load average: `sinf` returns `Unsupported`. NaN marks the
/// value unavailable instead of a zero reading.
pub fn load_average() -> LoadAvg {
    LoadAvg {
        one: f64::NAN,
        five: f64::NAN,
        fifteen: f64::NAN,
    }
}

/// `sinf` returns `None` for adapters without a utilization counter; keep the
/// gap as NaN instead of 0.0 %.
pub fn gpu_usage(usage: Option<f32>) -> f64 {
    usage.map(f64::from).unwrap_or(f64::NAN)
}

/// `sinf` exposes no GPU temperature on Windows; NaN marks it unavailable.
pub fn gpu_temperature() -> f32 {
    f32::NAN
}

/// Windows `sinf` has no name-only GPU fast path (it falls back to the full
/// DXGI query), so the full refresh runs every tick by default.
pub fn gpu_refresh_by_default() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_placeholders_are_marked_unavailable() {
        assert!(!open_files_supported());
        assert!(!process_state_supported());
        assert_eq!(run_time(1_000, 0), 0);
        assert_eq!(run_time(1_000, 400), 600);
        assert!(gpu_usage(None).is_nan());
        assert_eq!(gpu_usage(Some(12.5)), 12.5);
        assert!(gpu_temperature().is_nan());
        assert!(gpu_refresh_by_default());
        assert!(load_average().one.is_nan());
        let warmup = Duration::from_millis(230);
        assert_eq!(
            cpu_warmup_settle(Duration::from_millis(645), warmup),
            warmup
        );
    }
}
