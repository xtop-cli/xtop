//! Per-column sampling and piecewise-linear interpolation.

use super::spec::Series;

/// Resolve every series onto the columns. Each column samples the
/// piecewise-linear interpolant at its center index, and every sample
/// mapped into the column contributes its maximum too (peak preserving
/// when several samples share one column). The interpolation is what
/// turns a 30-point history into a continuous band instead of dotted
/// braille.
pub(super) fn column_peaks(width: usize, series: &[Series<'_>]) -> Vec<(f64, usize)> {
    let mut peaks: Vec<(f64, usize)> = vec![(0.0, 0); width];
    for (si, series) in series.iter().enumerate() {
        let vals = &series.values;
        let n = vals.len();
        if n < 2 {
            continue;
        }
        let scale = n - 1;
        let denom = width - 1;
        for (c, peak) in peaks.iter_mut().enumerate() {
            let center = c as f64 * scale as f64 / denom as f64;
            let mut v = interpolate(vals, center);
            // Samples mapped into this column: j with
            // floor(j * (W-1) / (n-1)) == c, i.e.
            // ceil(c*(n-1)/(W-1)) <= j < ceil((c+1)*(n-1)/(W-1)).
            let jlo = (c * scale).div_ceil(denom);
            let jhi = ((c + 1) * scale).div_ceil(denom).min(n);
            for &(_, y) in &vals[jlo.min(n - 1)..jhi] {
                if y.is_finite() && y > v {
                    v = y;
                }
            }
            if v.is_finite() && v > peak.0 {
                *peak = (v, si);
            }
        }
    }
    peaks
}

/// Piecewise-linear value at sample index `pos` (samples are x-ordered).
fn interpolate(vals: &[(f64, f64)], pos: f64) -> f64 {
    let n = vals.len();
    let base = (pos.floor() as usize).min(n - 1);
    let frac = pos - base as f64;
    let next = (base + 1).min(n - 1);
    let y0 = vals[base].1;
    let y1 = vals[next].1;
    if !y0.is_finite() {
        return y1;
    }
    if !y1.is_finite() {
        return y0;
    }
    y0 + (y1 - y0) * frac
}
