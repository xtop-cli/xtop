//! GPU snapshot mapping (with the cached native fallback).

use sinf::gpu::Gpus;
use xtop_addon_api::model::GpuInfo;

use super::super::super::platform;
use super::super::SinfProvider;

pub(crate) fn map_gpus(gpus: &Gpus, fallback: &[GpuInfo]) -> Vec<GpuInfo> {
    if gpus.is_empty() {
        return fallback.to_vec();
    }
    gpus.iter()
        .map(|gpu| {
            let name = match (gpu.vendor(), gpu.model()) {
                (Some(vendor), Some(model)) => format!("{vendor} {model}"),
                (Some(vendor), None) => vendor.to_string(),
                (None, Some(model)) => model.to_string(),
                (None, None) => "GPU".to_string(),
            };
            GpuInfo {
                name,
                usage: platform::gpu_usage(gpu.usage()),
                temperature: platform::gpu_temperature(),
                memory_total: gpu.total_memory().unwrap_or(0),
                memory_used: gpu.used_memory().unwrap_or(0),
            }
        })
        .collect()
}

impl SinfProvider {
    pub(crate) fn gpu_info_inner(&self) -> Vec<GpuInfo> {
        map_gpus(&self.gpus, &self.fallback_gpus)
    }
}
