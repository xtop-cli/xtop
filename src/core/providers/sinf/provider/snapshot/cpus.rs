//! CPU snapshot mapping.

use super::super::SinfProvider;
use crate::core::plugin_contract::model::CpuInfo;

pub(super) fn cpus(provider: &SinfProvider) -> Vec<CpuInfo> {
    provider
        .sys
        .cpus()
        .iter()
        .enumerate()
        .map(|(index, cpu)| {
            let state = provider
                .cpu_details
                .per_cpu
                .iter()
                .find(|state| state.cpu_index == index);
            CpuInfo {
                name: cpu.name().to_string(),
                usage: cpu.usage() as f64,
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
