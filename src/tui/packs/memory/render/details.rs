//! Extended memory details line.

use crate::core::pack::glyph::to_color;
use crate::tui::packs::shared::util::{format_bytes, truncate_chars, Painter, ROLE_DIM};
use ratatui::prelude::*;
use ratatui::Frame;
use xtop_addon_api::model::SystemSnapshot;

/// Draw the extended sinf memory details line when meaningful.
pub(super) fn draw_details(
    f: &mut Frame,
    snap: &SystemSnapshot,
    inner: Rect,
    y: u16,
    palette: &[[u8; 3]; 16],
) -> u16 {
    // Extended sinf memory details: one dim line with the page-cache/buffer
    // share and the memory PSI when the kernel exposes it. The line is only
    // drawn when at least one field is meaningful (nonzero cache/buffers,
    // measurable pressure or a zram device); the chart below keeps whatever
    // rows remain.
    let Some(details) = &snap.details.memory else {
        return y;
    };
    let leftover = (inner.y + inner.height).saturating_sub(y);
    let cache = details.cached + details.buffers;
    let pressure = details
        .memory_pressure
        .filter(|pressure| pressure.avg10 > 0.0);
    let has_zram = !details.zram.is_empty();
    if !((cache > 0 || pressure.is_some() || has_zram) && leftover > 2 && inner.width >= 20) {
        return y;
    }
    let mut parts = Vec::new();
    if cache > 0 {
        parts.push(format!("cache {}", format_bytes(cache)));
    }
    if let Some(pressure) = pressure {
        parts.push(format!("psi {:.1}%", pressure.avg10));
    }
    if has_zram {
        parts.push(format!("zram {}", details.zram.len()));
    }
    let line = parts.join(" · ");
    let mut painter = Painter::new(f.buffer_mut());
    painter.text(
        inner.x,
        y,
        &truncate_chars(&line, inner.width as usize),
        Style::default().fg(to_color(palette[ROLE_DIM])),
    );
    y + 1
}
