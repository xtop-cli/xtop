use ratatui::layout::Rect;
use ratatui::Frame;
use xtop_layer_api::scene::Scene;
use xtop_layer_api::LayerDescription;

use crate::core::layers::{self, InstalledLayer};
use crate::core::state::AppState;

use super::super::render::render_scene;
use super::super::{help, notice};

#[allow(clippy::too_many_arguments)]
pub(super) fn draw(
    f: &mut Frame,
    area: Rect,
    scene: &Scene,
    state: &mut AppState,
    installed: &InstalledLayer,
    description: &LayerDescription,
    show_help: bool,
    notice_text: Option<&str>,
) {
    let theme = layers::to_layer_theme(&state.current_theme);
    render_scene(f, area, scene, state, &theme);
    if show_help {
        help::render(f, area, installed, description, &theme);
    }
    if let Some(message) = notice_text {
        notice::render(f, area, message, &theme);
    }
}
