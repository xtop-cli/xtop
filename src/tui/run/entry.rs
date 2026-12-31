use crate::tui::terminal;

use super::session::run_session;

/// Run the interactive TUI loop, restoring the terminal on every outcome.
pub fn run() -> anyhow::Result<()> {
    run_with_layer(None)
}

/// Run the interactive TUI with a specific layer selected.
pub fn run_layer(layer: String) -> anyhow::Result<()> {
    run_with_layer(Some(layer))
}

pub(super) fn run_with_layer(layer: Option<String>) -> anyhow::Result<()> {
    terminal::install_panic_hook();
    let mut terminal = terminal::init()?;
    let result = run_session(&mut terminal, layer);
    let restored = terminal::restore();
    match (result, restored) {
        (Err(error), _) => Err(error),
        (Ok(()), Err(error)) => Err(error.into()),
        (Ok(()), Ok(())) => Ok(()),
    }
}
