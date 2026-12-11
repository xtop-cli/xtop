//! GPU snapshot mapping (with the cached native fallback).

use super::super::SinfProvider;
use crate::core::plugin_contract::model::GpuInfo;

impl SinfProvider {
    pub(crate) fn gpu_info_inner(&self) -> Vec<GpuInfo> {
        if self.gpus.is_empty() {
            return self.fallback_gpus.clone();
        }
        self.gpus
            .iter()
            .map(|gpu| {
                let name = match (gpu.vendor(), gpu.model()) {
                    (Some(vendor), Some(model)) => format!("{vendor} {model}"),
                    (Some(vendor), None) => vendor.to_string(),
                    (None, Some(model)) => model.to_string(),
                    (None, None) => "GPU".to_string(),
                };
                GpuInfo {
                    name,
                    usage: gpu.usage().unwrap_or(0.0) as f64,
                    temperature: 0.0,
                    memory_total: gpu.total_memory().unwrap_or(0),
                    memory_used: gpu.used_memory().unwrap_or(0),
                }
            })
            .collect()
    }
}
