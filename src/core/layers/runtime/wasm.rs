//! WASM layer execution routed through an installed runtime provider.

use std::time::Duration;

use serde_json::Value;
use xtop_layer_api::{GuestDescriptor, GuestKind, LayerRequest};

use super::provider::ProviderClient;
use crate::core::layers::InstalledLayer;

pub(crate) struct WasmLayer {
    provider: ProviderClient,
    entry: String,
}

impl WasmLayer {
    pub(crate) fn new(installed: &InstalledLayer) -> Result<Self, String> {
        let provider = ProviderClient::connect("wasm")?;
        Ok(Self {
            provider,
            entry: installed.entry.display().to_string(),
        })
    }

    pub(crate) fn send(
        &mut self,
        request: &LayerRequest,
        timeout: Duration,
    ) -> Result<Value, String> {
        let guest = GuestDescriptor {
            kind: Some(GuestKind::Layer),
            runtime: "wasm".to_string(),
            path: self.entry.clone(),
            entry: None,
            manifest: None,
        };
        let params = serde_json::to_value(request).map_err(|error| error.to_string())?;
        self.provider.execute(guest, "request", params, timeout)
    }

    pub(crate) fn kill(&mut self) {}
}
