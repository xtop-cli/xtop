//! CLI entry point: reset signals, dispatch commands and fall back to the TUI.

use crate::core::assets::ensure_default_assets;

use super::global;
use super::routes;

/// Run the CLI. No arguments (or an unrecognized positional command) starts
/// the TUI; unknown flags are usage errors instead of accidentally opening
/// the interactive app.
pub fn run() -> anyhow::Result<()> {
    super::platform::reset_sigpipe();
    let args: Vec<String> = std::env::args().collect();

    if args.len() > 1 {
        if let Some(result) = routes::dispatch(&args) {
            return result;
        }
        if let Some(result) = global::handle(&args) {
            return result;
        }
    }

    ensure_default_assets();
    super::commands::tui::run_tui()
}
