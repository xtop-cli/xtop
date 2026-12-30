//! CPU core selection and core-spec parsing.

use serde_json::Value;

use super::value::string;

/// Parse a CPU-core subset spec: `"all"` or a comma list of ids and inclusive
/// ranges, e.g. `"0,2,4-7"` (machine-share).
///
/// `"all"`/absent keys yield [`CoreSelection::All`]; a valid spec yields
/// [`CoreSelection::Ids`] with ascending, deduplicated ids. Malformed specs
/// also yield `All` — renderers must never break on a bad value.
pub fn core_selection(options: &Value, key: &str) -> CoreSelection {
    match string(options, key) {
        None | Some("all") => CoreSelection::All,
        Some(spec) => match parse_core_spec(spec) {
            Some(ids) => CoreSelection::Ids(ids),
            None => CoreSelection::All,
        },
    }
}

/// How the cpu widget restricts the logical cores it shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreSelection {
    /// Every core the snapshot carries (the default).
    All,
    /// A concrete set of `cpu_id` numbers from a `"0,2,4-7"` spec.
    Ids(Vec<usize>),
}

impl CoreSelection {
    /// Resolve the selection against the snapshot's cores: matching ids are
    /// kept (sorted ascending by `cpu_id`); an empty or unmatched selection
    /// falls back to every core so the widget never goes blank.
    pub fn resolve<'a>(
        &self,
        cpus: &'a [xtop_addon_api::model::CpuInfo],
    ) -> Vec<&'a xtop_addon_api::model::CpuInfo> {
        match self {
            CoreSelection::All => cpus.iter().collect(),
            CoreSelection::Ids(ids) => {
                let selected: Vec<&xtop_addon_api::model::CpuInfo> = ids
                    .iter()
                    .filter_map(|id| cpus.iter().find(|cpu| cpu.cpu_id == *id))
                    .collect();
                if selected.is_empty() {
                    cpus.iter().collect()
                } else {
                    selected
                }
            }
        }
    }
}

/// Parse `"0,2,4-7"` into `[0, 2, 4, 5, 6, 7]`.
///
/// Rules: comma-separated items; an item is either a plain id or an inclusive
/// `a-b` range (`a <= b`); ids are non-negative. Any malformed item makes the
/// whole spec invalid (`None`). The result is sorted and deduplicated.
pub fn parse_core_spec(spec: &str) -> Option<Vec<usize>> {
    let mut ids: Vec<usize> = Vec::new();
    for item in spec.split(',') {
        let item = item.trim();
        if item.is_empty() {
            return None;
        }
        if let Some((a, b)) = item.split_once('-') {
            let start: usize = a.trim().parse().ok()?;
            let end: usize = b.trim().parse().ok()?;
            if start > end {
                return None;
            }
            ids.extend(start..=end);
        } else {
            ids.push(item.parse().ok()?);
        }
    }
    ids.sort_unstable();
    ids.dedup();
    Some(ids)
}
