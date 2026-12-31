//! JSON inventory for `xtop info`.

use crate::core::assets;
use crate::core::config;
use serde_json::{json, Value};

use super::probe::{count_assets, enabled_features, tool_available};

pub(super) fn info_value() -> Value {
    json!({
        "schema": 1,
        "version": env!("CARGO_PKG_VERSION"),
        "target": {
            "os": std::env::consts::OS,
            "arch": std::env::consts::ARCH,
        },
        "features": enabled_features(),
        "paths": {
            "config": config::config_dir(),
            "themes": assets::themes_dir(),
            "layouts": assets::layouts_dir(),
            "installed_manifest": assets::installed_manifest_path(),
            "catalog": assets::catalog_url(),
        },
        "asset_files": {
            "themes": count_assets(&assets::themes_dir()),
            "layouts": count_assets(&assets::layouts_dir()),
        },
        "tools": {
            "curl": tool_available("curl"),
            "git": tool_available("git"),
            "cargo": tool_available("cargo"),
        },
    })
}
