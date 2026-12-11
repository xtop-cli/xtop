//! Runtime extension addon host (process actions).

use serde_json::{json, Value};

use super::contract::{AddonKind, AddonProtocol};
use crate::core::addons::discover;
use crate::core::addons::host::ProcessHost;

/// One installed process extension addon.
pub(crate) struct ExtensionAddon {
    host: ProcessHost,
}

impl ExtensionAddon {
    /// Load the installed extension addon with `id`.
    pub(crate) fn load(id: &str) -> Option<Self> {
        let addon = discover::list(AddonKind::Extension)
            .into_iter()
            .find(|addon| addon.manifest.id == id)?;
        if addon.manifest.protocol != AddonProtocol::ProcessJsonV1 {
            eprintln!(
                "[addon:extension:{}] unsupported protocol {}",
                addon.manifest.id,
                addon.manifest.protocol.as_str()
            );
            return None;
        }
        Some(Self {
            host: ProcessHost::new(addon.entrypoint?),
        })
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
    let mut addon = ExtensionAddon::load(id)?;
    let result = addon.execute(action, params);
    Some(result)
}
