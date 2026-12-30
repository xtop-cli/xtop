use xtop_addon_api::model::ProcessInfo;

pub(super) fn sort_processes(rows: &mut [&ProcessInfo], column: &str, descending: bool) {
    rows.sort_by(|a, b| {
        let ordering = match column.to_ascii_lowercase().as_str() {
            "pid" => a.pid.cmp(&b.pid),
            "name" => a.name.cmp(&b.name),
            "memory" | "mem" => a.memory.cmp(&b.memory),
            "threads" | "thr" => a.thread_count.cmp(&b.thread_count),
            "command" | "cmd" => a.cmd.cmp(&b.cmd),
            _ => a.cpu_usage.total_cmp(&b.cpu_usage),
        };
        if descending {
            ordering.reverse()
        } else {
            ordering
        }
    });
}
