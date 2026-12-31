use xtop_layer_api::{LayerDescription, LayerState};

use crate::core::layers::{self, InstalledLayer, LayerSession};
use crate::core::state::AppState;

#[allow(clippy::too_many_arguments)]
pub(super) fn handle_key(
    key: &str,
    show_help: &mut bool,
    state: &mut AppState,
    description: &LayerDescription,
    layer_state: &mut LayerState,
    session: &mut LayerSession,
    installed: &InstalledLayer,
    notice: &mut Option<String>,
) {
    if key == "ctrl+c" {
        state.should_quit = true;
        return;
    }
    if key == "escape" && *show_help {
        *show_help = false;
        return;
    }
    if key == "?" {
        *show_help = !*show_help;
        return;
    }
    if let Some(action) = description.actions.iter().find(|action| {
        action
            .keys
            .iter()
            .any(|bound| bound.eq_ignore_ascii_case(key))
    }) {
        let config = layers::load_config(installed);
        let args = action
            .params
            .as_ref()
            .map(|params| vec![params.to_string()])
            .unwrap_or_default();
        match session.command(&action.id, args, config) {
            Ok(response) => {
                if let Some(update) = response.state {
                    *layer_state = update.retain_declared(&description.state);
                }
                if response.exit_code != 0 {
                    let text = if response.stderr.trim().is_empty() {
                        format!("{} failed", action.id)
                    } else {
                        response.stderr.trim().to_string()
                    };
                    *notice = Some(text);
                } else if !response.stdout.trim().is_empty() {
                    *notice = Some(response.stdout.trim().to_string());
                }
            }
            Err(error) => *notice = Some(error),
        }
        return;
    }
    if key == "q" || key == "escape" {
        state.should_quit = true;
    }
}
