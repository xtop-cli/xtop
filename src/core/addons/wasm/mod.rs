//! Runtime widget host for sandboxed WASM addons (`wasm_v1`).
//!
//! Widget modules are installed as widget addons (`~/.config/xtop/widget/<id>/`)
//! and loaded with [`load_wasm`]; [`discover`] also scans bare `*.wasm` files in
//! the legacy `~/.config/xtop/wasm/` directory (`XTOP_WASM_DIR` overrides it).
//! The external `xtop-wasm-host` helper owns the sandbox and speaks JSON lines;
//! ticks send `render` and cache the draw list, frames replay the cached list
//! without talking to the helper, and reload/shutdown replace or stop it.

mod bridge;
mod client;
mod host;
pub(crate) mod replay;

#[cfg(test)]
mod tests;

pub(crate) use bridge::ProviderAddonHost;
pub(crate) use host::{discover, host_available, load_wasm};
pub(crate) use xtop_addon_api::widget as contract;

/// Environment variable overriding the widget directory.
pub(crate) const DIR_ENV: &str = "XTOP_WASM_DIR";

/// The conventional directory name under the kernel config dir.
pub(crate) const DIR_NAME: &str = "wasm";
