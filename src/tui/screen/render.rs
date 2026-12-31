use crate::core::layout::{detect_effective_layout, EffectiveLayout};
use crate::core::state::{AppState, FullScreenWidget, InputMode};
use crate::tui::layout::render_layout;
use crate::tui::overlay::{help, palette};
use ratatui::Frame;

use super::addon_action::render_addon_action_overlay;
use super::notice::render_notice;
use super::plugins::plugin_widgets;
use super::search::render_search_overlay;
use super::views::{render_fullscreen, render_minimal, render_too_small, render_widget_fullscreen};

pub fn render(f: &mut Frame, state: &mut AppState) {
    let area = f.area();

    if area.width < 40 || area.height < 8 {
        render_too_small(f, state, area);
        return;
    }

    if state.show_help {
        help::render(f, state, area);
        return;
    }

    if let Some(name) = state.preview_widget.clone() {
        render_widget_fullscreen(f, state, area, &name);
    } else if state.full_screen_widget != FullScreenWidget::None {
        render_fullscreen(f, state, area);
    } else {
        let mode = detect_effective_layout(area.width, area.height, state.layout_mode);
        let pw = plugin_widgets(state);

        if mode == EffectiveLayout::Minimal {
            render_minimal(f, state, area);
        } else {
            // The engine walks the layout tree while widget renderers run
            // against `state`; hand it an unaliased copy of the current layout
            // definition (small: a bounded tree of node names).
            let def = state.current_layout().clone();
            render_layout(f, state, area, &def, &pw);
        }
    }

    if state.input_mode == InputMode::Searching {
        render_search_overlay(f, state, area);
    } else if state.input_mode == InputMode::CommandPalette {
        palette::render(f, state, area);
    } else if state.input_mode == InputMode::AddonAction {
        render_addon_action_overlay(f, state, area);
    }

    if state.notice.is_some() && state.input_mode != InputMode::CommandPalette {
        render_notice(f, state, area);
    }
}
