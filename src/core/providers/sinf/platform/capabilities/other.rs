//! Non-Windows capability values: the historical unix behavior.

use std::time::Duration;

use sinf::system::System;
use xtop_addon_api::model::LoadAvg;

/// Unix process handles are cheap to read per process.
pub fn open_files_supported() -> bool {
    true
}

/// Unix process states come from the real kernel state.
pub fn process_state_supported() -> bool {
    true
}

/// Task lists are cached per process on unix; their length is the count.
pub fn thread_count(process: &sinf::system::Process) -> u64 {
    process.tasks().map(|tasks| tasks.len() as u64).unwrap_or(0)
}

/// Process age from a valid start timestamp.
pub fn run_time(now: u64, start_time: u64) -> u64 {
    now.saturating_sub(start_time)
}

/// Initialization time counts toward the CPU sampling warm-up.
pub fn cpu_warmup_settle(init_elapsed: Duration, warmup: Duration) -> Duration {
    warmup.saturating_sub(init_elapsed)
}

/// Load averages from `sinf` (zeros when the platform has no source).
pub fn load_average() -> LoadAvg {
    System::load_average().unwrap_or_default()
}

/// Missing GPU utilization stays 0.0 on unix.
pub fn gpu_usage(usage: Option<f32>) -> f64 {
    usage.unwrap_or(0.0) as f64
}

/// Unix GPU temperature default stays 0.0 (nvidia-smi fills real values).
pub fn gpu_temperature() -> f32 {
    0.0
}

/// The fast name-only GPU path exists on Linux; no per-tick refresh by default.
pub fn gpu_refresh_by_default() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn other_platforms_keep_historical_values() {
        assert!(open_files_supported());
        assert!(process_state_supported());
        assert_eq!(run_time(1_000, 400), 600);
        assert_eq!(gpu_usage(None), 0.0);
        assert_eq!(gpu_usage(Some(12.5)), 12.5);
        assert_eq!(gpu_temperature(), 0.0);
        assert!(!gpu_refresh_by_default());
        assert!(load_average().one.is_finite());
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
