use crate::core::pack::WidgetState;
use ratatui::layout::Rect;
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use super::super::format::process_lines;
use super::super::{section, Palette};

pub(super) fn render_process_section(
    f: &mut Frame,
    state: &dyn WidgetState,
    area: Rect,
    colors: &Palette,
) {
    let block = section(
        state,
        format!("Processes ({})", state.process_sort_label()),
        colors,
    );
    let inner = block.inner(area);
    f.render_widget(block, area);
    if inner.width == 0 || inner.height == 0 {
        return;
    }
    let lines = process_lines(state, inner.width as usize, inner.height as usize, colors);
    f.render_widget(Paragraph::new(lines), inner);
}
