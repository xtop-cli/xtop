//! Bootstrap: assemble the live application state for a command run.

use std::fs;
use std::path::Path;
#[cfg(any(feature = "plugin-wasm", feature = "plugin-external"))]
use std::path::PathBuf;

use crate::core::config;
use crate::core::plugins::PluginManager;
use crate::core::providers::sinf::SinfProvider;
use crate::core::providers::CompositeProvider;
use crate::core::state::AppState;
use crate::core::theme::load_all_themes;
use xtop_layout::{default_layouts, load_layouts_from_dir, merge_layouts, LayoutDef};

#[cfg(feature = "plugin-samurai")]
use xtop_plugin_samurai::SamuraiPlugin;

pub(crate) fn build_plugin_manager(state: &mut AppState, cfg_dir: &Path) -> PluginManager {
    let plugins_dir = cfg_dir.join("plugins");
    fs::create_dir_all(&plugins_dir).ok();
    let mut mgr = PluginManager::new(plugins_dir);

    // Register plugins behind feature flags.
    register_plugins(&mut mgr, state);
    // Optional runtime widget hosts (external guests, not compiled in).
    register_wasm_widgets(&mut mgr, state, cfg_dir);
    register_external_widgets(&mut mgr, state, cfg_dir);

    mgr
}

/// Register the optional compile-time plugins.
#[cfg(feature = "plugin-samurai")]
pub(crate) fn register_plugins(mgr: &mut PluginManager, state: &mut AppState) {
    let plugin = Box::new(SamuraiPlugin::new());
    if let Err(e) = mgr.register(plugin, state) {
        eprintln!("[xtop] failed to load samurai plugin: {e}");
    }
}

/// No plugins selected at compile time.
#[cfg(not(feature = "plugin-samurai"))]
fn register_plugins(_mgr: &mut PluginManager, _state: &mut AppState) {}

/// Widget directory under the config dir, overridable by an environment
/// variable (used by both runtime widget hosts).
#[cfg(any(feature = "plugin-wasm", feature = "plugin-external"))]
fn runtime_widget_dir(cfg_dir: &Path, env: &str, name: &str) -> PathBuf {
    std::env::var_os(env)
        .map(PathBuf::from)
        .unwrap_or_else(|| cfg_dir.join(name))
}

/// Register WASM widgets discovered in the user config dir (`wasm/`).
#[cfg(feature = "plugin-wasm")]
pub(crate) fn register_wasm_widgets(mgr: &mut PluginManager, state: &mut AppState, cfg_dir: &Path) {
    let dir = runtime_widget_dir(
        cfg_dir,
        xtop_plugin_wasm::DIR_ENV,
        xtop_plugin_wasm::DIR_NAME,
    );
    for plugin in xtop_plugin_wasm::discover(&dir) {
        if let Err(e) = mgr.register(plugin, state) {
            eprintln!("[xtop] failed to register wasm widget: {e}");
        }
    }
}

#[cfg(not(feature = "plugin-wasm"))]
fn register_wasm_widgets(_mgr: &mut PluginManager, _state: &mut AppState, _cfg_dir: &Path) {}

/// Register helper-process widgets discovered in `external/`.
#[cfg(feature = "plugin-external")]
pub(crate) fn register_external_widgets(
    mgr: &mut PluginManager,
    state: &mut AppState,
    cfg_dir: &Path,
) {
    let dir = runtime_widget_dir(
        cfg_dir,
        xtop_plugin_external::DIR_ENV,
        xtop_plugin_external::DIR_NAME,
    );
    for plugin in xtop_plugin_external::discover(&dir) {
        if let Err(e) = mgr.register(plugin, state) {
            eprintln!("[xtop] failed to register external widget: {e}");
        }
    }
}

#[cfg(not(feature = "plugin-external"))]
fn register_external_widgets(_mgr: &mut PluginManager, _state: &mut AppState, _cfg_dir: &Path) {}

// ---------------------------------------------------------------------------
// CLI subcommands
// ---------------------------------------------------------------------------

/// Load the effective layouts: the embedded base Dashboard first, then the
/// JSONC files in the user layouts directory (user files override by name).
pub fn load_layout_defs() -> Vec<LayoutDef> {
    let layouts_dir = config::config_dir().join("layouts");
    merge_layouts(default_layouts(), load_layouts_from_dir(&layouts_dir))
}

/// Assemble a fully initialized `AppState` for a command run.
pub fn initialize_state(cfg_dir: &Path) -> anyhow::Result<AppState> {
    let sinf_provider = SinfProvider::try_new()
        .map_err(|error| anyhow::anyhow!("failed to initialize sinf: {error}"))?;
    let composite = CompositeProvider::new(Box::new(sinf_provider));

    let themes = load_all_themes();
    let cfg = config::load_config();

    // Layouts: embedded defaults first; user files from the config dir then
    // override defaults by name (user wins) — see `xtop_layout::merge_layouts`.
    let layout_defs = load_layout_defs();

    let mut state = AppState::new(Box::new(composite), themes, cfg, layout_defs);

    // Build and register plugins, then wire their providers into the state.
    let plugin_mgr = build_plugin_manager(&mut state, cfg_dir);
    let extra_providers = plugin_mgr.collect_data_providers();
    state.init_plugins(plugin_mgr, extra_providers);

    let disabled = state.disabled_plugins.clone();
    for id in disabled {
        let _ = state.set_plugin_enabled(&id, false);
    }

    Ok(state)
}
