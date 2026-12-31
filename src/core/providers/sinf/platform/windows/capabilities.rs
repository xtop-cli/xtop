//! Windows capability values: unavailable fields stay marked unavailable
//! instead of being presented as readings.

use std::time::Duration;

use xtop_addon_api::model::LoadAvg;

/// Resolving open files on Windows duplicates each disk handle (~60-80 ms per
/// batch of top processes); opt in with `XTOP_OPEN_FILES=1`.
pub fn open_files_supported() -> bool {
    std::env::var("XTOP_OPEN_FILES").is_ok_and(|value| {
        matches!(
            value.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "yes" | "on"
        )
    })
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

/// CPU times are sampled natively by sinf; count initialization toward the
/// warm-up like the other backends.
pub fn cpu_warmup_settle(init_elapsed: Duration, warmup: Duration) -> Duration {
    warmup.saturating_sub(init_elapsed)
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

/// Names-only GPU enumeration is available through sinf on Windows, so full
/// usage/memory stays opt-in through `XTOP_GPU_DETAILS`.
pub fn gpu_refresh_by_default() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_placeholders_are_marked_unavailable() {
        assert!(!process_state_supported());
        assert_eq!(run_time(1_000, 0), 0);
        assert_eq!(run_time(1_000, 400), 600);
        assert!(gpu_usage(None).is_nan());
        assert_eq!(gpu_usage(Some(12.5)), 12.5);
        assert!(gpu_temperature().is_nan());
        assert!(!gpu_refresh_by_default());
        assert!(load_average().one.is_nan());
        let warmup = Duration::from_millis(230);
        assert_eq!(
            cpu_warmup_settle(Duration::from_millis(50), warmup),
            Duration::from_millis(180)
        );
        assert_eq!(
            cpu_warmup_settle(Duration::from_millis(645), warmup),
            Duration::ZERO
        );
    }
}
