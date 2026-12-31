//! Individual `xtop doctor` checks.

use std::fs;
use std::path::Path;

use crate::core::assets;
use crate::core::config::{self, Config};

use super::check::Check;
use super::probe::tool_available;

pub(super) fn check_dir_writable(name: &'static str, dir: &Path) -> Check {
    if let Err(error) = fs::create_dir_all(dir) {
        return Check::fail(name, format!("cannot create {}: {error}", dir.display()));
    }
    let probe = dir.join(format!(".xtop-doctor-{}", std::process::id()));
    let result = fs::write(&probe, b"ok").and_then(|_| fs::remove_file(&probe));
    match result {
        Ok(()) => Check::ok(name, dir.display().to_string()),
        Err(error) => Check::fail(name, format!("cannot write in {}: {error}", dir.display())),
    }
}

pub(super) fn check_config_parse() -> Check {
    let path = config::config_path();
    if !path.exists() {
        return Check::warn(
            "config.json",
            format!("missing at {}; run 'xtop --gen-config'", path.display()),
        );
    }
    let data = match fs::read_to_string(&path) {
        Ok(data) => data,
        Err(error) => return Check::fail("config.json", format!("cannot read: {error}")),
    };
    match serde_json::from_str::<Config>(&data) {
        Ok(_) => Check::ok("config.json", path.display().to_string()),
        Err(error) => Check::fail("config.json", format!("invalid JSON schema: {error}")),
    }
}

pub(super) fn check_base_asset(name: &'static str, path: &Path) -> Check {
    if path.is_file() {
        Check::ok(name, path.display().to_string())
    } else {
        Check::warn(
            name,
            format!("missing at {}; run 'xtop --gen-config'", path.display()),
        )
    }
}

pub(super) fn check_manifest() -> Check {
    let path = assets::installed_manifest_path();
    if !path.exists() {
        return Check::ok("assets.json", "not present; no catalog assets installed");
    }
    match fs::read_to_string(&path).and_then(|data| {
        serde_json::from_str::<serde_json::Value>(&data)
            .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))
    }) {
        Ok(_) => Check::ok("assets.json", path.display().to_string()),
        Err(error) => Check::fail("assets.json", format!("invalid manifest: {error}")),
    }
}

pub(super) fn check_tool(name: &'static str, tool: &str) -> Check {
    if tool_available(tool) {
        Check::ok(name, "available")
    } else {
        Check::warn(name, format!("'{tool}' not found on PATH"))
    }
}
