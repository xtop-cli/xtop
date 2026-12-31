use std::collections::HashSet;
use std::path::{Path, PathBuf};

use super::super::client;
use super::widget::WasmWidgetPlugin;
use crate::core::plugins::runtime::Plugin;

/// Load one `.wasm` widget module as a plugin (same host path as [`discover`]).
pub(crate) fn load_wasm(path: &Path) -> Result<Box<dyn Plugin>, String> {
    WasmWidgetPlugin::load(path).map(|plugin| Box::new(plugin) as Box<dyn Plugin>)
}

/// Whether an installed runtime provider for WASM is available.
pub(crate) fn host_available() -> bool {
    client::available()
}

/// Discover `.wasm` widgets in `dir`, one plugin per module. A missing dir is
/// empty; missing helper skips modules once; duplicate names keep the first.
pub(crate) fn discover(dir: &Path) -> Vec<Box<dyn Plugin>> {
    let mut plugins: Vec<Box<dyn Plugin>> = Vec::new();
    let mut names: HashSet<String> = HashSet::new();

    let Ok(entries) = std::fs::read_dir(dir) else {
        return plugins;
    };
    let mut paths: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|e| e.to_str()) == Some("wasm"))
        .collect();
    paths.sort();
    if paths.is_empty() || !host_available() {
        return plugins;
    }

    for path in paths {
        match load_wasm(&path) {
            Ok(plugin) => {
                let name = plugin.manifest().id;
                if !names.insert(name.clone()) {
                    eprintln!(
                        "[xtop] wasm widget '{}' in {} ignored: name already loaded",
                        name,
                        path.display()
                    );
                    continue;
                }
                plugins.push(plugin);
            }
            Err(error) => {
                eprintln!(
                    "[xtop] wasm widget {} failed to load: {error}",
                    path.display()
                );
            }
        }
    }
    plugins
}
