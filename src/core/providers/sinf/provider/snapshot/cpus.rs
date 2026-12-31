//! CPU snapshot mapping.

use sinf::system::{CpuDetails, System};
use xtop_addon_api::model::CpuInfo;

use super::super::SinfProvider;

pub(crate) fn map_cpus(sys: &System, details: &CpuDetails, usages: &[f64]) -> Vec<CpuInfo> {
    sys.cpus()
        .iter()
        .enumerate()
        .map(|(index, cpu)| {
            let state = details
                .per_cpu
                .iter()
                .find(|state| state.cpu_index == index);
            let usage = match usages.get(index) {
                Some(value) => *value,
                None if usages.is_empty() => cpu.usage() as f64,
                None => f64::NAN,
            };
            CpuInfo {
                name: cpu.name().to_string(),
                usage,
                cpu_id: index,
                frequency: cpu.frequency(),
                governor: state
                    .and_then(|state| state.governor.clone())
                    .unwrap_or_default(),
                temp_c: state.and_then(|state| state.temperature_celsius),
            }
        })
        .collect()
}

pub(super) fn cpus(provider: &SinfProvider) -> Vec<CpuInfo> {
    map_cpus(&provider.sys, &provider.cpu_details, &provider.cpu_usages)
}
