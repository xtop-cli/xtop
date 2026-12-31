//! Generic runtime-provider bridge client.

mod transport;

use std::time::Duration;

use serde_json::Value;
use xtop_layer_api::{GuestDescriptor, ProviderOperation, ProviderRequest};

use super::line::LineProcess;
use crate::core::layers::{discover, InstalledLayer};

pub(crate) struct ProviderClient {
    pub(super) layer: InstalledLayer,
    pub(super) process: Option<LineProcess>,
    pub(super) next_id: u64,
}

impl ProviderClient {
    /// Connect to the installed native provider layer declaring `runtime`.
    pub(crate) fn connect(runtime: &str) -> Result<Self, String> {
        let layer = discover::list()
            .into_iter()
            .find(|layer| provides_runtime(layer, runtime))
            .ok_or_else(|| {
                format!(
                    "no runtime provider for '{runtime}'; install one with 'xtop layer install {runtime}'"
                )
            })?;
        if layer.manifest.runtime != xtop_layer_api::LayerRuntime::Native {
            return Err(format!(
                "runtime provider '{}' must be a native layer",
                layer.manifest.name
            ));
        }
        Ok(Self {
            layer,
            process: None,
            next_id: 0,
        })
    }

    /// Execute one guest request through the provider (`Execute` operation).
    pub(crate) fn execute(
        &mut self,
        guest: GuestDescriptor,
        method: &str,
        params: Value,
        timeout: Duration,
    ) -> Result<Value, String> {
        let request = ProviderRequest {
            operation: ProviderOperation::Execute,
            guest: Some(guest),
            method: method.to_string(),
            params,
            ..ProviderRequest::default()
        };
        self.request(request, timeout)
            .map(|response| response.result)
    }
}

fn provides_runtime(layer: &InstalledLayer, runtime: &str) -> bool {
    if let Some(guest) = &layer.manifest.guest_runtime {
        if guest.id == runtime {
            return true;
        }
    }
    layer
        .manifest
        .provides
        .iter()
        .any(|provided| provided == runtime)
}

/// Whether an installed native provider declares `runtime`.
pub(crate) fn provider_available(runtime: &str) -> bool {
    discover::list()
        .into_iter()
        .any(|layer| provides_runtime(&layer, runtime))
}
