use xtop_layer_api::LayerManifest;

use super::format::format_command_line;

/// Help for a layer root (`xtop <layer> --help`).
pub(crate) fn layer_help(manifest: &LayerManifest) -> String {
    let name = &manifest.name;
    let mut out = String::new();
    out.push_str(&format!("xtop {name} - {}\n\n", manifest.description));
    out.push_str(&format!("Usage:\n  xtop {name} [command] [options]\n\n"));
    if !manifest.commands.is_empty() {
        out.push_str("Commands:\n");
        for command in &manifest.commands {
            out.push_str(&format_command_line(name, command, 0));
        }
        out.push('\n');
    }
    if !manifest.actions.is_empty() {
        out.push_str("Actions:\n");
        for action in &manifest.actions {
            let keys = if action.keys.is_empty() {
                String::new()
            } else {
                format!(" [{}]", action.keys.join(", "))
            };
            out.push_str(&format!("  {:<16} {}{}\n", action.id, action.title, keys));
        }
        out.push('\n');
    }
    if !manifest.config.fields.is_empty() {
        out.push_str("Config (xtop layer config):\n");
        for field in &manifest.config.fields {
            out.push_str(&format!(
                "  {:<20} {} (default: {})\n",
                field.key, field.description, field.default
            ));
        }
        out.push('\n');
    }
    if !manifest.state.is_empty() {
        let fields: Vec<String> = manifest
            .state
            .iter()
            .map(|field| format!("{field:?}").to_lowercase())
            .collect();
        out.push_str(&format!("State: {}\n\n", fields.join(", ")));
    }
    out.push_str(&format!(
        "Runtime: {} · version {} · sdk {}\n",
        manifest.runtime.as_str(),
        manifest.version,
        manifest.sdk_version
    ));
    out.push_str("Options:\n  -h, --help    Show this help and exit");
    out
}
