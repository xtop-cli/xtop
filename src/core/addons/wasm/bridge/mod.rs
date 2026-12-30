//! Provider-backed transport for `wasm_v1` addons (plugin/effect/extension).

use std::path::PathBuf;
use std::time::Duration;

use serde_json::Value;
use xtop_addon_api::{AddonKind, ProcessRequest, ProcessResponse};
use xtop_layer_api::{GuestDescriptor, GuestKind};

use crate::core::layers::ProviderBridge;

/// One wasm addon guest executed through the installed runtime provider.
pub(crate) struct ProviderAddonHost {
    bridge: ProviderBridge,
    guest: GuestDescriptor,
    next_id: u64,
}

impl ProviderAddonHost {
    /// Connect to the provider for one addon kind and wasm entrypoint.
    pub(crate) fn connect(kind: AddonKind, entrypoint: PathBuf) -> Result<Self, String> {
        let guest_kind = guest_kind(kind)?;
        let bridge = ProviderBridge::connect("wasm")?;
        let guest = GuestDescriptor {
            kind: Some(guest_kind),
            runtime: "wasm".to_string(),
            path: entrypoint.display().to_string(),
            entry: None,
            manifest: None,
        };
        Ok(Self {
            bridge,
            guest,
            next_id: 0,
        })
    }

    /// Send one process-protocol style request through the guest `request` ABI.
    pub(crate) fn request_timeout(
        &mut self,
        method: &str,
        params: Value,
        timeout: Duration,
    ) -> Result<Value, String> {
        self.next_id = self.next_id.wrapping_add(1);
        let id = self.next_id;
        let request = ProcessRequest::new(id, method, params);
        let payload = serde_json::to_value(&request).map_err(|error| error.to_string())?;
        let response = self
            .bridge
            .execute(self.guest.clone(), "request", payload, timeout)?;
        let response: ProcessResponse = serde_json::from_value(response)
            .map_err(|error| format!("invalid wasm addon response: {error}"))?;
        if response.id != 0 && response.id != id {
            return Err(format!(
                "wasm addon response id {} does not match request {}",
                response.id, id
            ));
        }
        if let Some(error) = response.error {
            return Err(error);
        }
        Ok(response.result.unwrap_or(Value::Null))
    }

    /// Send one request with the default addon timeout.
    pub(crate) fn request(&mut self, method: &str, params: Value) -> Result<Value, String> {
        self.request_timeout(method, params, Duration::from_millis(5_000))
    }

    pub(crate) fn shutdown(&mut self) {
        let _ = self.bridge.execute(
            self.guest.clone(),
            "shutdown",
            Value::Null,
            Duration::from_millis(500),
        );
    }
}

impl Drop for ProviderAddonHost {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn guest_kind(kind: AddonKind) -> Result<GuestKind, String> {
    match kind {
        AddonKind::Plugin => Ok(GuestKind::Plugin),
        AddonKind::Effect => Ok(GuestKind::Effect),
        AddonKind::Widget => Ok(GuestKind::Widget),
        AddonKind::Extension => Ok(GuestKind::Extension),
        other => Err(format!(
            "wasm_v1 does not support {} addons",
            other.dir_name()
        )),
    }
}
