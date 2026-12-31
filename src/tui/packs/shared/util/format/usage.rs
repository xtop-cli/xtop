//! Combined used/total and used/free size readouts.

use super::bytes::{decimals_for, format_bytes_short, scale_bytes};

/// `used` over `total` in one compact string sharing a unit when both land
/// on the same scale (`7.29/93.8 GB`), falling back to two sized values when
/// they do not.
pub fn format_used_over_total(used: u64, total: u64) -> String {
    let (uv, uu) = scale_bytes(used as f64);
    let (tv, tu) = scale_bytes(total as f64);
    if uu == tu {
        // One shared precision from the larger side (usually the total), so
        // `7.29/93.8 GB` and `50/250 GB` both read naturally.
        let decimals = decimals_for(tv);
        format!("{uv:.decimals$}/{tv:.decimals$} {uu}")
    } else {
        format!(
            "{} / {}",
            format_bytes_short(used),
            format_bytes_short(total)
        )
    }
}

/// `used` and `free` in one compact string sharing a unit when both land
/// on the same scale (`used 8.0 GB · free 7.0 GB`), falling back to two
/// sized values when they do not (UX9.6 used+free readouts).
pub fn format_used_free(used: u64, free: u64) -> String {
    let (uv, uu) = scale_bytes(used as f64);
    let (fv, fu) = scale_bytes(free as f64);
    if uu == fu {
        // One decimal below 100 (mid-size rows stay compact), integer from
        // 100 of the same unit up (`used 50 GB · free 200 GB`).
        let decimals = if uv.max(fv) >= 100.0 { 0 } else { 1 };
        format!("used {uv:.decimals$} {uu} · free {fv:.decimals$} {fu}")
    } else {
        format!(
            "used {} · free {}",
            format_bytes_short(used),
            format_bytes_short(free)
        )
    }
}
