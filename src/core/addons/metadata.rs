//! Optional action metadata read from an installed addon manifest.
//!
//! The [`AddonManifest`](super::contract::AddonManifest) contract does not carry
//! actions, so the kernel reads the extra `actions` key from the manifest
//! JSON itself. Unknown keys are ignored by the API, which keeps published
//! addons compatible.

use std::fs;
use std::path::Path;

use super::contract::AddonKind;
use serde::Deserialize;

use super::InstalledAddon;

/// One action an addon declares for discovery (CLI and TUI).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AddonAction {
    pub name: String,
    pub description: String,
    /// Optional default params passed to `execute`.
    pub params: String,
}

#[derive(Debug, Default, Deserialize)]
struct ActionsDocument {
    #[serde(default)]
    actions: Vec<RawAction>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum RawAction {
    Name(String),
    Detail {
        name: String,
        #[serde(default)]
        description: Option<String>,
        #[serde(default)]
        params: Option<String>,
    },
}

/// Declared actions for one installed addon.
///
/// Widget addons get the three kernel-supported WASM actions when the
/// manifest does not declare any, so clicking a widget in the TUI still has
/// something useful to run.
pub(crate) fn actions(addon: &InstalledAddon) -> Vec<AddonAction> {
    let mut actions = read(&addon.dir);
    if actions.is_empty() && addon.manifest.kind == AddonKind::Widget {
        actions = vec![
            action("status", "Show widget status"),
            action("render", "Dump the last draw list"),
            action("reload", "Reload the WASM module"),
        ];
    }
    actions
}

fn action(name: &str, description: &str) -> AddonAction {
    AddonAction {
        name: name.to_string(),
        description: description.to_string(),
        params: String::new(),
    }
}

/// Read declared actions from `<dir>/manifest.json`; malformed or absent
/// metadata yields an empty list.
fn read(dir: &Path) -> Vec<AddonAction> {
    let Ok(text) = fs::read_to_string(dir.join("manifest.json")) else {
        return Vec::new();
    };
    parse(&text)
}

fn parse(text: &str) -> Vec<AddonAction> {
    let Ok(document) = serde_json::from_str::<ActionsDocument>(text) else {
        return Vec::new();
    };
    document
        .actions
        .into_iter()
        .filter_map(|raw| match raw {
            RawAction::Name(name) if !name.trim().is_empty() => {
                let name = name.trim().to_string();
                Some(AddonAction {
                    name,
                    description: String::new(),
                    params: String::new(),
                })
            }
            RawAction::Detail {
                name,
                description,
                params,
            } if !name.trim().is_empty() => Some(AddonAction {
                name: name.trim().to_string(),
                description: description.unwrap_or_default(),
                params: params.unwrap_or_default(),
            }),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_names_and_details() {
        let actions = parse(
            r#"{
                "id": "demo",
                "actions": [
                    "ping",
                    {"name": "summary", "description": "Show summary", "params": "{}"}
                ]
            }"#,
        );
        assert_eq!(actions.len(), 2);
        assert_eq!(actions[0].name, "ping");
        assert_eq!(actions[1].name, "summary");
        assert_eq!(actions[1].description, "Show summary");
        assert_eq!(actions[1].params, "{}");
    }

    #[test]
    fn ignores_blank_and_malformed_actions() {
        assert!(parse(r#"{"actions": ["", {"description": "no name"}]}"#).is_empty());
        assert!(parse("not json").is_empty());
    }
}
