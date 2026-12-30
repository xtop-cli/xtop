//! Byte quantities, scaling and compact byte formatting.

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
pub(super) fn decimals_for(value: f64) -> usize {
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
