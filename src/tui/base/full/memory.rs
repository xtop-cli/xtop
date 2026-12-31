use crate::core::pack::WidgetState;
use ratatui::layout::Rect;
use ratatui::Frame;
use xtop_addon_api::model::SystemSnapshot;

use super::super::format::memory_line;
use super::super::Palette;
use super::render::render_section_lines;

pub(super) fn render_memory_section(
    f: &mut Frame,
    state: &dyn WidgetState,
    snap: &SystemSnapshot,
    area: Rect,
    colors: &Palette,
) {
    render_section_lines(
        f,
        state,
        area,
        "Memory / Swap",
        colors,
        vec![memory_line(state, snap, colors)],
    );
}
