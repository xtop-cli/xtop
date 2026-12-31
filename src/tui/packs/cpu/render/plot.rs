//! History plot preparation and machine-wide values.

use crate::core::pack::WidgetState;
use crate::tui::packs::shared::chart;
use crate::tui::packs::shared::options::CpuChart;
use xtop_addon_api::model::CpuInfo;

use crate::tui::packs::cpu::chart::average_history;

/// The history plot data of one chart mode (owned, mode-specific).
pub(super) enum Plot {
    /// One machine-wide average series (heat coloring).
    Average(Vec<(f64, f64)>),
    /// One series per shown core with its ramp role.
    PerCore(Vec<(usize, Vec<(f64, f64)>)>),
}

impl Plot {
    /// Chart series derived from this plot.
    pub(super) fn series(&self) -> Vec<chart::Series<'_>> {
        match self {
            Plot::Average(avg) => vec![chart::Series {
                values: avg,
                role: None,
            }],
            Plot::PerCore(groups) => groups
                .iter()
                .map(|(i, h)| chart::Series {
                    values: h,
                    role: Some(crate::tui::packs::shared::util::series_role(*i)),
                })
                .collect(),
        }
    }
}

/// The series the chart mode plots, when a chartable history exists.
pub(super) fn build_plot(
    state: &dyn WidgetState,
    shown: &[&CpuInfo],
    chart_mode: CpuChart,
) -> Option<Plot> {
    match chart_mode {
        CpuChart::Average => {
            let avg = average_history(state);
            (avg.len() >= 2).then_some(Plot::Average(avg))
        }
        CpuChart::PerCore => {
            let mut owned: Vec<(usize, Vec<(f64, f64)>)> = Vec::new();
            for (i, core) in shown.iter().enumerate() {
                let history: Vec<(f64, f64)> = state
                    .cpu_history()
                    .get(core.cpu_id)
                    .map(|h| h.iter().copied().collect())
                    .unwrap_or_default();
                if history.len() >= 2 {
                    owned.push((i, history));
                }
            }
            (!owned.is_empty()).then_some(Plot::PerCore(owned))
        }
    }
}

/// Machine-wide average usage over every snapshot core (0 with none).
pub(super) fn machine_avg(state: &dyn WidgetState) -> f64 {
    state
        .snapshot()
        .map(|s| {
            if s.cpus.is_empty() {
                0.0
            } else {
                s.cpus.iter().map(|c| c.usage).sum::<f64>() / s.cpus.len() as f64
            }
        })
        .unwrap_or(0.0)
}

/// The maximum temperature over the shown cores that report one.
pub(super) fn shown_max_temp(shown: &[&CpuInfo]) -> Option<f32> {
    shown
        .iter()
        .filter_map(|c| c.temp_c)
        .fold(None, |acc: Option<f32>, t| {
            Some(match acc {
                None => t,
                Some(a) => a.max(t),
            })
        })
}
