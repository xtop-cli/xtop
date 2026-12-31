//! Slow platform probes (batteries, mount options and GPU fallbacks).

use super::super::platform::shared::read_gpu_info_nvidia_smi;
use super::super::platform::{read_batteries, read_gpu_info_from_sysfs, read_mount_options};
use super::{SinfProvider, BATTERIES_INTERVAL, GPU_FALLBACK_INTERVAL, MOUNT_OPTIONS_INTERVAL};
use std::time::{Duration, Instant};

impl SinfProvider {
    /// Refresh slow probes only when their cadence elapsed and data is needed.
    pub(super) fn refresh_slow_probes(&mut self) {
        let now = Instant::now();
        if stale(self.last_batteries, BATTERIES_INTERVAL, now) {
            self.batteries = read_batteries();
            self.last_batteries = Some(now);
        }
        if needs_mount_options(&self.disks)
            && stale(self.last_mount_options, MOUNT_OPTIONS_INTERVAL, now)
        {
            self.mount_options = read_mount_options();
            self.last_mount_options = Some(now);
        }
        if self.gpus.needs_fallback() && stale(self.last_fallback_gpus, GPU_FALLBACK_INTERVAL, now)
        {
            self.fallback_gpus = fallback_gpus();
            self.last_fallback_gpus = Some(now);
        }
    }
}

fn stale(last: Option<Instant>, interval: Duration, now: Instant) -> bool {
    last.is_none_or(|last| now.duration_since(last) >= interval)
}

fn needs_mount_options(disks: &sinf::disk::Disks) -> bool {
    disks.iter().any(|disk| disk.mount_options().is_empty())
}

pub(super) fn fallback_gpus() -> Vec<xtop_addon_api::model::GpuInfo> {
    let mut gpus = read_gpu_info_nvidia_smi();
    if gpus.is_empty() {
        gpus.extend(read_gpu_info_from_sysfs());
    }
    gpus
}
