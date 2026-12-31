//! Widget addon and bare wasm discovery registration.

use std::path::{Path, PathBuf};

use crate::core::plugins::PluginManager;
use crate::core::state::AppState;

/// Register `wasm_v1` widget addons installed under the widget kind.
pub(super) fn register_addon_widgets(mgr: &mut PluginManager, state: &mut AppState) {
    use xtop_addon_api::{AddonKind, AddonProtocol};

    let widgets = crate::core::addons::list(AddonKind::Widget);
    if widgets.is_empty() {
        return;
    }
    if !crate::core::addons::wasm::host_available() {
        eprintln!(
            "[xtop] wasm_v1 widget addons are installed but no runtime provider for 'wasm' is available; install one with 'xtop layer install wasm'"
        );
        return;
    }
    for addon in widgets {
        if addon.manifest.protocol != AddonProtocol::WasmV1 {
            eprintln!(
                "[xtop] widget addon '{}' uses {}; only wasm_v1 widgets are runnable",
                addon.manifest.id,
                addon.manifest.protocol.as_str()
            );
            continue;
        }
        let Some(entrypoint) = addon.entrypoint.as_deref() else {
            eprintln!(
                "[xtop] widget addon '{}' has no entrypoint",
                addon.manifest.id
            );
            continue;
        };
        match crate::core::addons::wasm::load_wasm(entrypoint) {
            Ok(plugin) => {
                if let Err(error) = mgr.register(plugin, state) {
                    eprintln!(
                        "[xtop] failed to register widget addon '{}': {error}",
                        addon.manifest.id
                    );
                }
            }
            Err(error) => eprintln!(
                "[xtop] failed to load widget addon '{}' from {}: {error}",
                addon.manifest.id,
                entrypoint.display()
            ),
        }
    }
}

/// Widget directory under the config dir, overridable by an environment
/// variable.
fn runtime_widget_dir(cfg_dir: &Path, env: &str, name: &str) -> PathBuf {
    std::env::var_os(env)
        .map(PathBuf::from)
        .unwrap_or_else(|| cfg_dir.join(name))
}

/// Register WASM widgets discovered in the user config dir (`wasm/`).
pub(crate) fn register_wasm_widgets(mgr: &mut PluginManager, state: &mut AppState, cfg_dir: &Path) {
    let dir = runtime_widget_dir(
        cfg_dir,
        crate::core::addons::wasm::DIR_ENV,
        crate::core::addons::wasm::DIR_NAME,
    );
    for plugin in crate::core::addons::wasm::discover(&dir) {
        if let Err(e) = mgr.register(plugin, state) {
            eprintln!("[xtop] failed to register wasm widget: {e}");
        }
    }
}
