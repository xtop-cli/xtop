//! Top-level command table for the hand-written CLI.

use super::commands;
use xtop_addon_api::AddonKind;

/// Dispatch a known top-level command, or `None` when the argument is not
/// one of the CLI commands.
pub(super) fn dispatch(args: &[String]) -> Option<anyhow::Result<()>> {
    match args[1].as_str() {
        "plugin" => Some(commands::addon::typed_command(AddonKind::Plugin, args)),
        "effect" | "effects" => Some(commands::addon::typed_command(AddonKind::Effect, args)),
        "widget" | "widgets" => Some(commands::addon::typed_command(AddonKind::Widget, args)),
        "extension" | "extensions" => {
            Some(commands::addon::typed_command(AddonKind::Extension, args))
        }
        "status" => Some(commands::status::status_command(args)),
        "processes" => Some(commands::processes::processes_command(args)),
        "hardware" => Some(commands::hardware::hardware_command(args)),
        "connections" => Some(commands::connections::connections_command(args)),
        "watch" => Some(commands::watch::watch_command(args)),
        "info" => Some(commands::system::info_command(args)),
        "doctor" => Some(commands::system::doctor_command(args)),
        "completions" => Some(commands::completions::completions_command(args)),
        "update" => Some(commands::update::update_command(args)),
        "theme" | "themes" => Some(commands::theme::theme_command(args)),
        "addon" | "addons" => Some(commands::addon::addon_command(args)),
        "layout" | "layouts" => Some(commands::layout::layout_command(args)),
        "config" => Some(commands::config::config_command(args)),
        "layer" | "layers" => Some(commands::layer::layer_command(args)),
        _ => commands::layer::maybe_layer_command(args),
    }
}
