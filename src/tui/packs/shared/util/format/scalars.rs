//! Uptime, power and total-basis CPU share formatting.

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
