//! Swap JSON section.

use crate::cli::format::finite;
use serde_json::{json, Value};
use xtop_addon_api::model::SystemSnapshot;

pub(super) fn swap_value(snapshot: &SystemSnapshot) -> Value {
    json!({
        "total_bytes": snapshot.swap.total,
        "used_bytes": snapshot.swap.used,
        "free_bytes": snapshot.swap.free,
        "percent": finite(snapshot.swap.percent),
    })
}
