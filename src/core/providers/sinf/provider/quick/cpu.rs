use std::time::{Duration, Instant};

use sinf::system::{RefreshKind, System};
use xtop_addon_api::model::{SystemInfo, SystemSnapshot};

use super::super::super::platform;
use super::super::refresh::cpu_refresh_kind;
use super::super::snapshot::cpus::map_cpus;
use super::super::system_info::initial_system_info;

const WARMUP_MS: u64 = 230;

pub(crate) fn cpu() -> Result<(SystemSnapshot, SystemInfo), String> {
    let started = Instant::now();
    let sampler = platform::CpuUsage::new();
    let kind = RefreshKind::nothing().with_cpu(cpu_refresh_kind());
    let mut sys = System::new_with_specifics(kind).map_err(|error| error.to_string())?;
    let settle = platform::cpu_warmup_settle(started.elapsed(), Duration::from_millis(WARMUP_MS));
    if !settle.is_zero() {
        std::thread::sleep(settle);
    }
    sys.refresh_specifics(kind);
    let usages = sampler.sample();
    let details = sys.cpu_details();
    let info = initial_system_info(&sys, &details);
    let cpus = map_cpus(&sys, &details, &usages);
    let snapshot = SystemSnapshot {
        cpus,
        cpu_temp: details.temperature_celsius.unwrap_or(0.0) as f64,
        sys_info: info.clone(),
        ..Default::default()
    };
    Ok((snapshot, info))
}
