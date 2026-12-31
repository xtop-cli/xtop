//! Narrow-box summary line.

use crate::tui::packs::shared::util::{truncate_chars, Painter};
use ratatui::prelude::*;
use ratatui::Frame;
use xtop_addon_api::model::SystemSnapshot;

use crate::tui::packs::memory::options::avail_percent;

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_summary(
    f: &mut Frame,
    snap: &SystemSnapshot,
    inner: Rect,
    show_memory: bool,
    show_available: bool,
    show_swap: bool,
    fg_color: Color,
) {
    let mut text = String::new();
    if show_memory {
        text.push_str(&format!("RAM {:.0}%", snap.memory.percent));
    }
    if show_available && avail_percent(&snap.memory).is_some() {
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(&format!("AVL {:.0}%", avail_percent(&snap.memory).unwrap()));
    }
    if show_swap {
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(&format!("SWP {:.0}%", snap.swap.percent));
    }
    let mut painter = Painter::new(f.buffer_mut());
    painter.text(
        inner.x,
        inner.y,
        &truncate_chars(&text, inner.width as usize),
        Style::default().fg(fg_color),
    );
}
