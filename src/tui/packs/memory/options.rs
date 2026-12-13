//! Section selection and derivable memory values.

use crate::tui::packs::shared::options::name_list;
use serde_json::Value;

/// Chart minimum width; narrower boxes show the section rows only.
pub(crate) const CHART_MIN_WIDTH: u16 = 14;
/// Percent cell width (right-aligned `100%`).
pub(crate) const PCT_WIDTH: u16 = 4;
/// Below this width both meters collapse to a single summary line.
pub(crate) const SUMMARY_MAX_WIDTH: u16 = 10;
/// The label column width (`RAM`/`SWP` + gap before the percent cell).
pub(crate) const LABEL_PREFIX: u16 = 4;
/// Width of the RAM free-share braille spark (UX9.6).
pub(crate) const FREE_SPARK_W: u16 = 6;
/// The rows show the used+free detail from this inner width up.
pub(crate) const USED_FREE_MIN_WIDTH: u16 = 34;

/// The available share of RAM as a percentage of the total (`0..=100`),
/// derivable only when the snapshot carries a nonzero total.
pub(crate) fn avail_percent(
    memory: &crate::core::plugin_contract::model::MemoryInfo,
) -> Option<f64> {
    if memory.total == 0 {
        None
    } else {
        Some(memory.available as f64 / memory.total as f64 * 100.0)
    }
}

/// Sections picked by the `sections` option. Unknown entries are ignored; an
/// empty/missing list keeps all sections (never break rendering).
pub(crate) fn selected_sections(opts: Option<&Value>) -> (bool, bool, bool) {
    let Some(list) = opts.and_then(|o| name_list(o, "sections")) else {
        return (true, true, true);
    };
    let mut memory = false;
    let mut available = false;
    let mut swap = false;
    for name in &list {
        match name.as_str() {
            "memory" => memory = true,
            "available" => available = true,
            "swap" => swap = true,
            _ => {}
        }
    }
    if !memory && !available && !swap {
        (true, true, true)
    } else {
        (memory, available, swap)
    }
}
