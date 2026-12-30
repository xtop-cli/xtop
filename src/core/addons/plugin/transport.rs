use std::fmt;
use std::path::PathBuf;

use serde_json::Value;
use xtop_addon_api::AddonProtocol;

use crate::core::addons::host::ProcessHost;
use crate::core::addons::wasm::ProviderAddonHost;

/// Transport for a plugin addon: process JSON lines or wasm via provider.
pub(super) enum PluginHost {
    Process(ProcessHost),
    Wasm(Box<ProviderAddonHost>),
}

impl PluginHost {
    pub(super) fn for_protocol(
        protocol: AddonProtocol,
        entrypoint: PathBuf,
    ) -> Result<Self, String> {
        match protocol {
            AddonProtocol::ProcessJsonV1 => Ok(Self::Process(ProcessHost::new(entrypoint))),
            AddonProtocol::WasmV1 => {
                let host =
                    ProviderAddonHost::connect(xtop_addon_api::AddonKind::Plugin, entrypoint)?;
                Ok(Self::Wasm(Box::new(host)))
            }
            other => Err(format!(
                "plugin addons need process_json_v1 or wasm_v1, got {}",
                other.as_str()
            )),
        }
    }

    pub(super) fn request(&mut self, method: &str, params: Value) -> Result<Value, String> {
        match self {
            Self::Process(host) => host.request(method, params),
            Self::Wasm(host) => host.request(method, params),
        }
    }

    pub(super) fn shutdown(&mut self) {
        match self {
            Self::Process(host) => host.shutdown(),
            Self::Wasm(host) => host.shutdown(),
        }
    }
}

impl fmt::Debug for PluginHost {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Process(_) => f.write_str("plugin process host"),
            Self::Wasm(_) => f.write_str("plugin wasm provider host"),
        }
    }
}
