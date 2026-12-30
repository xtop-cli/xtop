//! Byte-per-second rate formatting.

use super::bytes::{decimals_for, scale_bytes};

/// Format a byte-per-second rate the same way as [`format_bytes_short`](super::bytes::format_bytes_short) but
/// with the `/s` unit (so `33.03 KB/s` reads `33.0 KB/s` in narrow rows).
pub fn format_rate(speed: f64) -> String {
    let (value, unit) = scale_bytes(speed);
    let decimals = decimals_for(value);
    format!("{value:.decimals$} {unit}/s")
}
