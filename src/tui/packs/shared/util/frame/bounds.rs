//! History chart x-axis bounds.

/// X-axis bounds for a history chart: from the first to the last sample,
/// widened to at least one unit so ratatui never sees an empty span.
pub fn x_bounds(data: &[(f64, f64)]) -> [f64; 2] {
    match (data.first(), data.last()) {
        (Some(&(x0, _)), Some(&(x1, _))) if x1 > x0 => [x0, x1],
        (Some(&(x, _)), _) => [x, x + 1.0],
        _ => [0.0, 100.0],
    }
}
