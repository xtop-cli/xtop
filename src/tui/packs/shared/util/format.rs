//! Human-readable formatting for the widget rows and titles.

pub fn format_bytes(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut unit_idx = 0;
    while size >= 1024.0 && unit_idx < UNITS.len() - 1 {
        size /= 1024.0;
        unit_idx += 1;
    }
    format!("{:.2} {}", size, UNITS[unit_idx])
}

/// Split a byte count into a scaled value and its unit (`"B".."TB"`,
/// 1024 steps).
pub fn scale_bytes(bytes: f64) -> (f64, &'static str) {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes.max(0.0);
    let mut unit_idx = 0;
    while size >= 1024.0 && unit_idx < UNITS.len() - 1 {
        size /= 1024.0;
        unit_idx += 1;
    }
    (size, UNITS[unit_idx])
}

/// Decimals for a scaled value: 0 for zero and at/above 100, 1 at/above
/// 10, else 2 (small magnitudes keep their precision: `0.34 B/s`,
/// `7.29 GB`).
fn decimals_for(value: f64) -> usize {
    if value == 0.0 || value >= 100.0 {
        0
    } else if value >= 10.0 {
        1
    } else {
        2
    }
}

/// Format a byte count with adaptive decimals for compact rows: the scaled
/// value keeps 0 decimals at/above 100, 1 at/above 10, 2 below (so `93.80 GB`
/// reads `93.8 GB` and a tiny 512-byte file stays `512 B`).
pub fn format_bytes_short(bytes: u64) -> String {
    let (value, unit) = scale_bytes(bytes as f64);
    let decimals = decimals_for(value);
    format!("{value:.decimals$} {unit}")
}

/// Format a byte-per-second rate the same way as [`format_bytes_short`] but
/// with the `/s` unit (so `33.03 KB/s` reads `33.0 KB/s` in narrow rows).
pub fn format_rate(speed: f64) -> String {
    let (value, unit) = scale_bytes(speed);
    let decimals = decimals_for(value);
    format!("{value:.decimals$} {unit}/s")
}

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

pub fn format_uptime(secs: u64) -> String {
    let days = secs / 86400;
    let hours = (secs % 86400) / 3600;
    let minutes = (secs % 3600) / 60;
    let seconds = secs % 60;
    format!("{}d {}h {}m {}s", days, hours, minutes, seconds)
}

/// Watts: one decimal below 100 W, integer from 100 W up (the cpu unified
/// bar and the compact power fallback share this formatting).
pub fn format_watts(w: f64) -> String {
    if w >= 100.0 {
        format!("{w:.0}")
    } else {
        format!("{w:.1}")
    }
}

/// A total-basis CPU share: one decimal below 10, integer otherwise
/// (machine-share style: `0.7`, `34`). Rounding is nearest (`9.99` → `10.0`).
pub fn format_total_cpu(value: f64) -> String {
    if value < 10.0 {
        format!("{value:.1}")
    } else {
        format!("{value:.0}")
    }
}
