//! Human-readable process table rendering.

use crate::cli::format::format_bytes;
use crate::core::plugin_contract::model::SystemSnapshot;
use crate::core::state::ProcessSortBy;

use crate::core::state::select_processes;

pub(crate) fn print_processes(
    snapshot: &SystemSnapshot,
    sort: ProcessSortBy,
    descending: bool,
    filter: &str,
    limit: usize,
) {
    println!(
        "{:<7} {:<24} {:>6} {:>12} {:<10} STATE",
        "PID", "NAME", "CPU%", "MEM", "USER"
    );
    for process in select_processes(snapshot, sort, descending, filter, limit) {
        println!(
            "{:<7} {:<24} {:>6.1} {:>12} {:<10} {}",
            process.pid,
            truncate(&process.name, 24),
            process.cpu_usage,
            format_bytes(process.memory),
            process.user_id.as_deref().unwrap_or("-"),
            process.state
        );
    }
}

fn truncate(value: &str, max: usize) -> String {
    if value.chars().count() <= max {
        value.to_string()
    } else {
        let mut out: String = value.chars().take(max.saturating_sub(1)).collect();
        out.push('~');
        out
    }
}
