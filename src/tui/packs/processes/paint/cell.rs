//! Cell dispatch by column kind.

use crate::core::pack::glyph::ChartCharset;
use crate::core::pack::WidgetState;
use crate::tui::packs::shared::processes::Column;
use crate::tui::packs::shared::util::Painter;
use ratatui::prelude::*;
use xtop_addon_api::model::ProcessInfo;

use crate::tui::packs::processes::options::Segment;

use super::name::paint_name_cell;
use super::numeric::paint_numeric;
use super::spark::paint_spark;
use super::text::paint_text;

/// Paint one data cell for a row. Column text is right-aligned for the
/// numeric columns, left for Name/User/Command; the Name column handles the
/// search highlight and the spark column its per-cell glyphs.
#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_cell(
    painter: &mut Painter,
    state: &dyn WidgetState,
    seg: &Segment,
    y: u16,
    p: &ProcessInfo,
    query: &str,
    cores: usize,
    charset: ChartCharset,
    spark_w: u16,
    accent: Color,
    bg: Color,
    fg: Color,
    row_bg: Color,
    is_selected: bool,
    tree_prefix: &str,
) {
    match seg.col {
        Column::Pid | Column::CpuCore | Column::CpuTotal | Column::Mem => {
            paint_numeric(painter, seg, y, p, cores, bg, fg, is_selected);
        }
        Column::User | Column::Command => {
            paint_text(painter, state, seg, y, p, bg, fg, is_selected);
        }
        Column::Spark => {
            paint_spark(painter, state, seg, y, p, charset, row_bg, bg, is_selected);
        }
        Column::Name => {
            paint_name_cell(
                painter,
                state,
                seg,
                y,
                p,
                query,
                accent,
                bg,
                fg,
                is_selected,
                tree_prefix,
            );
        }
    }
    let _ = spark_w;
}
