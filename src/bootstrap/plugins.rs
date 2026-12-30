//! Runtime addon plugin registration.

use std::fs;
use std::path::Path;

use crate::core::plugins::PluginManager;
use crate::core::state::AppState;

use super::register_wasm_widgets;
use super::widgets::register_addon_widgets;

pub(crate) fn build_plugin_manager(state: &mut AppState, cfg_dir: &Path) -> PluginManager {
    let plugins_dir = cfg_dir.join("plugins");
    fs::create_dir_all(&plugins_dir).ok();
    let mut mgr = PluginManager::new(plugins_dir);

    // Register runtime plugin addons found in <config>/plugin.
    register_addon_plugins(&mut mgr, state);
    // Register wasm_v1 widget addons found in <config>/widget.
    register_addon_widgets(&mut mgr, state);
    // Backward-compatible bare `.wasm` discovery in <config>/wasm.
    register_wasm_widgets(&mut mgr, state, cfg_dir);

    mgr
}

/// Register `process_json_v1` addons installed under the plugin kind.
fn register_addon_plugins(mgr: &mut PluginManager, state: &mut AppState) {
    for addon in crate::core::addons::list(xtop_addon_api::AddonKind::Plugin) {
        match crate::core::addons::AddonPlugin::new(addon) {
            Ok(plugin) => {
                if let Err(error) = mgr.register(Box::new(plugin), state) {
                    eprintln!("[xtop] failed to register addon plugin: {error}");
                }
            }
            Err(error) => eprintln!("[xtop] failed to load addon plugin: {error}"),
        }
    }
}
