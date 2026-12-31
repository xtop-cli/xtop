//! Shared formatting helpers for the headless CLI commands.

use std::io::{self, Write};

use serde_json::Value;

/// Render a byte count with binary units (`0 B`, `1.5 MiB`, ...).
pub(crate) fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit + 1 < UNITS.len() {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

/// Render an uptime in seconds as `1d 2h 3m`, `2h 3m` or `3m`.
pub(crate) fn format_uptime(seconds: u64) -> String {
    let days = seconds / 86_400;
    let hours = (seconds % 86_400) / 3_600;
    let minutes = (seconds % 3_600) / 60;
    if days > 0 {
        format!("{days}d {hours}h {minutes}m")
    } else if hours > 0 {
        format!("{hours}h {minutes}m")
    } else {
        format!("{minutes}m")
    }
}

/// Print a JSON value as pretty output without an intermediate String.
pub(crate) fn print_json(value: &Value) -> anyhow::Result<()> {
    let stdout = io::stdout();
    let mut out = stdout.lock();
    serde_json::to_writer_pretty(&mut out, value)
        .map_err(|error| anyhow::anyhow!("failed to encode JSON: {error}"))?;
    writeln!(out).map_err(|error| anyhow::anyhow!("failed to write JSON: {error}"))?;
    Ok(())
}

/// Replace non-finite floats with `0.0` so JSON output stays valid.
pub(crate) fn finite(value: f64) -> f64 {
    if value.is_finite() {
        value
    } else {
        0.0
    }
}

/// JSON number for finite floats, `null` for unavailable (non-finite) values.
pub(crate) fn finite_or_null(value: f64) -> Value {
    serde_json::Number::from_f64(value).map_or(Value::Null, Value::Number)
}
