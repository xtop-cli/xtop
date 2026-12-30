use std::collections::HashMap;
use std::time::{Duration, Instant};

use sinf::disk::Disks;
use sinf::gpu::Gpus;
use xtop_addon_api::model::{DiskIOInfo, SystemDetails, SystemInfo, SystemSnapshot};

use super::super::super::platform::read_batteries;
use super::super::construct::gpu_details_enabled;
use super::super::details::collect_disk_details;
use super::super::probes::fallback_gpus;
use super::super::snapshot::disks::map_disks;
use super::super::snapshot::gpu::map_gpus;

const WARMUP_MS: u64 = 230;

pub(crate) fn disks() -> Result<(SystemSnapshot, SystemInfo), String> {
    let disks = Disks::new_with_refreshed_list().map_err(|error| error.to_string())?;
    let details = collect_disk_details(&disks);
    let list = map_disks(&disks, &HashMap::new());
    let snapshot = SystemSnapshot {
        disks: list,
        details: SystemDetails {
            disks: details,
            ..Default::default()
        },
        ..Default::default()
    };
    Ok((snapshot, SystemInfo::default()))
}

pub(crate) fn disk_io() -> Result<(SystemSnapshot, SystemInfo), String> {
    let started = Instant::now();
    let mut disks = Disks::new_with_refreshed_list().map_err(|error| error.to_string())?;
    let settle = Duration::from_millis(WARMUP_MS).saturating_sub(started.elapsed());
    if !settle.is_zero() {
        std::thread::sleep(settle);
    }
    disks.refresh(true);
    let elapsed = started.elapsed().as_secs_f64().max(0.001);
    let disk_io = disks
        .iter()
        .map(|disk| {
            let usage = disk.usage();
            DiskIOInfo {
                name: disk.mount_point().to_string_lossy().to_string(),
                read_bytes: usage.total_read_bytes,
                write_bytes: usage.total_written_bytes,
                read_speed: usage.read_bytes as f64 / elapsed,
                write_speed: usage.written_bytes as f64 / elapsed,
            }
        })
        .collect();
    Ok((
        SystemSnapshot {
            disk_io,
            ..Default::default()
        },
        SystemInfo::default(),
    ))
}

pub(crate) fn battery() -> Result<(SystemSnapshot, SystemInfo), String> {
    Ok((
        SystemSnapshot {
            batteries: read_batteries(),
            ..Default::default()
        },
        SystemInfo::default(),
    ))
}

pub(crate) fn gpu() -> Result<(SystemSnapshot, SystemInfo), String> {
    let gpus = if gpu_details_enabled() {
        Gpus::new_with_refreshed_list()
    } else {
        Gpus::new_with_refreshed_names()
    }
    .map_err(|error| error.to_string())?;
    let fallback = if gpus.is_empty() {
        fallback_gpus()
    } else {
        Vec::new()
    };
    Ok((
        SystemSnapshot {
            gpus: map_gpus(&gpus, &fallback),
            ..Default::default()
        },
        SystemInfo::default(),
    ))
}
