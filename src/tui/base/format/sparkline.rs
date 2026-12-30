use std::collections::VecDeque;

const SPARK: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

pub(crate) fn spark(history: &VecDeque<(f64, f64)>, width: usize) -> String {
    let width = width.min(history.len());
    history
        .iter()
        .skip(history.len().saturating_sub(width))
        .map(|(_, value)| {
            let pct = if value.is_finite() {
                value.clamp(0.0, 100.0)
            } else {
                0.0
            };
            let idx = ((pct / 100.0) * (SPARK.len() - 1) as f64).round() as usize;
            SPARK[idx.min(SPARK.len() - 1)]
        })
        .collect()
}
