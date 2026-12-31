use std::time::Duration;

use serde_json::Value;
use xtop_addon_api::{AddonKind, AddonProtocol};

use crate::core::addons::host::ProcessHost;
use crate::core::addons::wasm::ProviderAddonHost;

/// Transport for an effect addon: process JSON lines or wasm via provider.
pub(super) enum EffectHost {
    Process(ProcessHost),
    Wasm(Box<ProviderAddonHost>),
}

impl EffectHost {
    pub(super) fn for_protocol(
        protocol: AddonProtocol,
        entrypoint: std::path::PathBuf,
    ) -> Result<Self, String> {
        match protocol {
            AddonProtocol::ProcessJsonV1 => {
                let mut host = ProcessHost::new(entrypoint);
                let _ = host.start();
                Ok(Self::Process(host))
            }
            AddonProtocol::WasmV1 => {
                let host = ProviderAddonHost::connect(AddonKind::Effect, entrypoint)?;
                Ok(Self::Wasm(Box::new(host)))
            }
            other => Err(format!(
                "effect addons need process_json_v1 or wasm_v1, got {}",
                other.as_str()
            )),
        }
    }

    #[cfg(test)]
    #[allow(dead_code)]
    pub(super) fn process(entrypoint: std::path::PathBuf) -> Self {
        let mut host = ProcessHost::new(entrypoint);
        let _ = host.start();
        Self::Process(host)
    }

    pub(super) fn request_timeout(
        &mut self,
        method: &str,
        params: Value,
        timeout: Duration,
    ) -> Result<Value, String> {
        match self {
            Self::Process(host) => host.request_timeout(method, params, timeout),
            Self::Wasm(host) => host.request_timeout(method, params, timeout),
        }
    }

    pub(super) fn shutdown(&mut self) {
        if let Self::Wasm(host) = self {
            host.shutdown();
        }
    }
}

impl Drop for EffectHost {
    fn drop(&mut self) {
        self.shutdown();
    }
}
