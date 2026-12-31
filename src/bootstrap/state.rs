//! Live application state initialization.

use std::path::Path;

use crate::core::config;
use crate::core::providers::sinf::SinfProvider;
use crate::core::providers::CompositeProvider;
use crate::core::state::AppState;
use crate::core::theme::load_all_themes;

use super::build_plugin_manager;
use super::load_layout_defs;

/// Assemble a fully initialized `AppState` for a command run.
pub fn initialize_state(cfg_dir: &Path) -> anyhow::Result<AppState> {
    let sinf_provider = SinfProvider::try_new()
        .map_err(|error| anyhow::anyhow!("failed to initialize sinf: {error}"))?;
    let composite = CompositeProvider::new(Box::new(sinf_provider));

    let themes = load_all_themes();
    let cfg = config::load_config();

    // Layouts: embedded defaults first; user files from the config dir then
    // override defaults by name (user wins) — see
    // `crate::core::layout::merge_layouts`.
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
