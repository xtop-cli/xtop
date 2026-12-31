//! Tall per-disk meter block composition.

use crate::core::pack::glyph::to_color;
use crate::core::pack::WidgetState;
use crate::tui::packs::shared::util::Painter;
use ratatui::prelude::*;
use xtop_addon_api::model::DiskInfo;

use super::bars::draw_bars;
use super::mount_line::draw_mount_line;
use super::roles::disk_roles;

/// One disk meter block inside `rows_h` (>= 2) rows starting at `y`: mount
/// line (label + right-aligned `NN% used/total` when it fits), then the
/// `U` used bar (with a second row), then the `A` available bar (with a
/// third row). Bars span their whole line — per-disk bars scale with the
/// box height.
#[allow(clippy::too_many_arguments)]
pub(crate) fn disk_block(
    painter: &mut Painter,
    state: &dyn WidgetState,
    inner: Rect,
    y: u16,
    rows_h: u16,
    disk: &DiskInfo,
    fg_color: Color,
    dim: Color,
) {
    let pct = disk.percent;
    let roles = disk_roles(state, disk);
    let palette = state.theme_palette();
    let color = to_color(palette[roles.role]);
    let avail_color = to_color(palette[roles.avail_role]);

    draw_mount_line(painter, state, inner, y, disk, pct, color, dim, fg_color);
    draw_bars(
        painter,
        inner,
        y,
        rows_h,
        pct,
        color,
        roles.avail_pct,
        avail_color,
        dim,
    );
}
