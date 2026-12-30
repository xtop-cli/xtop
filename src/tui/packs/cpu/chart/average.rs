//! The machine-wide average history series.

use crate::core::pack::WidgetState;

/// The machine-wide average history: per tick the mean over every core
/// history that has that tick.
pub(crate) fn average_history(state: &dyn WidgetState) -> Vec<(f64, f64)> {
    let histories = state.cpu_history();
    let max_len = histories.iter().map(|h| h.len()).max().unwrap_or(0);
    let mut avg: Vec<(f64, f64)> = Vec::new();
    for tick in 0..max_len {
        let mut sum = 0.0;
        let mut n = 0;
        for core_hist in histories {
            if tick < core_hist.len() {
                sum += core_hist[tick].1;
                n += 1;
            }
        }
        if n > 0 {
            let x = histories[0].get(tick).map(|&(x, _)| x).unwrap_or(0.0);
            avg.push((x, sum / n as f64));
        }
    }
    avg
}
