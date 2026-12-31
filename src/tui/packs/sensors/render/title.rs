//! Sensors frame title with the maximum temperature.

use crate::core::pack::WidgetState;

pub(super) fn frame_title(state: &dyn WidgetState) -> String {
    // Title max: `snapshot().cpu_temp` when the kernel reports one,
    // otherwise the maximum per-core `temp_c` (never fabricated).
    let snap_for_title = state.snapshot();
    let global_max = snap_for_title.map(|s| s.cpu_temp).unwrap_or(0.0);
    let core_max = snap_for_title
        .map(|s| {
            s.cpus
                .iter()
                .filter_map(|c| c.temp_c)
                .fold(0.0_f32, f32::max)
        })
        .unwrap_or(0.0);
    let max = if global_max > 0.0 {
        global_max
    } else {
        core_max as f64
    };
    if max > 0.0 {
        format!("Sensors (Max: {max:.1}°C)")
    } else {
        "Sensors".to_string()
    }
}
