//! Process name cell with optional tree prefix.

use crate::core::pack::glyph::to_color;
use crate::core::pack::WidgetState;
use crate::tui::packs::shared::util::{truncate_chars, Painter, ROLE_DIM};
use ratatui::prelude::*;
use xtop_addon_api::model::ProcessInfo;

use crate::tui::packs::processes::options::Segment;

use super::highlight::paint_name;

/// Paint the Name cell, prepending the tree connector when present.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_name_cell(
    painter: &mut Painter,
    state: &dyn WidgetState,
    seg: &Segment,
    y: u16,
    p: &ProcessInfo,
    query: &str,
    accent: Color,
    bg: Color,
    fg: Color,
    is_selected: bool,
    tree_prefix: &str,
) {
    if tree_prefix.is_empty() {
        let shown = truncate_chars(&p.name, seg.width as usize);
        paint_name(
            painter,
            seg.x,
            y,
            &shown,
            &p.name,
            query,
            accent,
            bg,
            fg,
            is_selected,
        );
    } else {
        let prefix = truncate_chars(tree_prefix, seg.width as usize);
        let prefix_w = prefix.chars().count() as u16;
        let style = if is_selected {
            Style::default().fg(bg)
        } else {
            Style::default().fg(to_color(state.theme_palette()[ROLE_DIM]))
        };
        painter.text(seg.x, y, &prefix, style);
        if prefix_w < seg.width {
            let shown = truncate_chars(&p.name, (seg.width - prefix_w) as usize);
            paint_name(
                painter,
                seg.x + prefix_w,
                y,
                &shown,
                &p.name,
                query,
                accent,
                bg,
                fg,
                is_selected,
            );
        }
    }
}
