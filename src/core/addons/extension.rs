//! Runtime extension addon host (process and wasm-via-provider actions).

use std::time::Duration;

use serde_json::{json, Value};

use crate::core::addons::discover;
use crate::core::addons::host::ProcessHost;
use crate::core::addons::wasm::ProviderAddonHost;
use xtop_addon_api::{AddonKind, AddonProtocol};

const EXTENSION_TIMEOUT: Duration = Duration::from_millis(30_000);

enum ExtensionHost {
    Process(ProcessHost),
    Wasm(Box<ProviderAddonHost>),
}

impl ExtensionHost {
    fn request(&mut self, method: &str, params: Value) -> Result<Value, String> {
        match self {
            Self::Process(host) => host.request_timeout(method, params, EXTENSION_TIMEOUT),
            Self::Wasm(host) => host.request_timeout(method, params, EXTENSION_TIMEOUT),
        }
    }

    fn shutdown(&mut self) {
        if let Self::Wasm(host) = self {
            host.shutdown();
        }
    }
}

/// One installed extension addon.
pub(crate) struct ExtensionAddon {
    host: ExtensionHost,
}

impl ExtensionAddon {
    fn new(protocol: AddonProtocol, entrypoint: std::path::PathBuf) -> Result<Self, String> {
        let host = match protocol {
            AddonProtocol::ProcessJsonV1 => ExtensionHost::Process(ProcessHost::new(entrypoint)),
            AddonProtocol::WasmV1 => ExtensionHost::Wasm(Box::new(ProviderAddonHost::connect(
                AddonKind::Extension,
                entrypoint,
            )?)),
            other => {
                return Err(format!(
                    "extension addons need process_json_v1 or wasm_v1, got {}",
                    other.as_str()
                ));
            }
        };
        Ok(Self { host })
    }

    /// Ask the extension to run one action and return its string result.
    pub(crate) fn execute(&mut self, action: &str, params: &str) -> Result<String, String> {
        let value = self
            .host
            .request("execute", json!({ "action": action, "params": params }))?;
        Ok(match value {
            Value::String(text) => text,
            other => other.to_string(),
        })
    }
}

/// Run one action on an installed extension addon.
///
/// `None` means no extension addon with that id is installed; the caller can
/// fall back to other addon kinds.
pub(crate) fn execute(id: &str, action: &str, params: &str) -> Option<Result<String, String>> {
    let addon = discover::list(AddonKind::Extension)
        .into_iter()
        .find(|addon| addon.manifest.id == id)?;
    let Some(entrypoint) = addon.entrypoint else {
        return Some(Err(format!("extension addon '{id}' has no entrypoint")));
    };
    let mut addon = match ExtensionAddon::new(addon.manifest.protocol, entrypoint) {
        Ok(addon) => addon,
        Err(error) => return Some(Err(error)),
    };
    let result = addon.execute(action, params);
    addon.host.shutdown();
    Some(result)
}
