//! User and command text cells.

use crate::core::pack::WidgetState;
use crate::tui::packs::shared::processes::{command_text, user_text, Column};
use crate::tui::packs::shared::util::{truncate_chars, Painter};
use ratatui::prelude::*;
use xtop_addon_api::model::ProcessInfo;

use crate::tui::packs::processes::options::Segment;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_text(
    painter: &mut Painter,
    state: &dyn WidgetState,
    seg: &Segment,
    y: u16,
    p: &ProcessInfo,
    bg: Color,
    fg: Color,
    is_selected: bool,
) {
    let text = match seg.col {
        Column::User => user_text(state, p),
        _ => command_text(p),
    };
    let mut style = Style::default();
    if is_selected {
        style = style.fg(bg);
    } else {
        style = style.fg(fg);
    }
    painter.text(seg.x, y, &truncate_chars(&text, seg.width as usize), style);
}
