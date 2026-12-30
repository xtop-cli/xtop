//! Meter row detail and bar-width geometry.

use crate::tui::packs::shared::util::{format_used_free, format_used_over_total};

use crate::tui::packs::memory::options::{FREE_SPARK_W, USED_FREE_MIN_WIDTH};

pub(super) struct MeterLayout {
    pub detail: String,
    pub detail_w: u16,
    pub wide_enough: bool,
    pub spark_on: bool,
    pub bar_w: u16,
}

pub(super) fn meter_layout(
    inner_width: u16,
    bar_total: u16,
    used: u64,
    total: u64,
    free: Option<u64>,
    free_spark: Option<&[f64]>,
) -> MeterLayout {
    let detail = match free {
        Some(f) => format_used_free(used, f),
        None => format_used_over_total(used, total),
    };
    let detail_w = detail.len() as u16;
    // The used/free detail needs a little more room than used/total; the
    // free braille spark only when the bar still keeps 6 cells after both.
    let wide_enough = inner_width >= USED_FREE_MIN_WIDTH && bar_total >= 6 + 1 + detail_w;
    let detail_w = if wide_enough { detail_w } else { 0 };
    let spark_on = wide_enough
        && free.is_some()
        && free_spark.is_some_and(|s| s.len() >= 2)
        && bar_total >= 6 + 1 + detail_w + 1 + FREE_SPARK_W;
    // Tail layout, right to left: the free-share spark (rightmost, when
    // it fits), then the detail text; the bar keeps at least 6 cells.
    let tail_w = if spark_on {
        1 + FREE_SPARK_W + detail_w
    } else if wide_enough {
        detail_w
    } else {
        0
    };
    let bar_w = bar_total.saturating_sub(tail_w + if wide_enough { 1 } else { 0 });
    MeterLayout {
        detail,
        detail_w,
        wide_enough,
        spark_on,
        bar_w,
    }
}
