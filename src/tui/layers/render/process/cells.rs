use xtop_addon_api::model::ProcessInfo;
use xtop_layer_api::scene::ProcessColumn;

use crate::core::pack::WidgetState;
use crate::core::state::AppState;

use super::super::process_format::{bytes, percent, spark};

pub(super) fn cell(app: &AppState, process: &ProcessInfo, column: ProcessColumn) -> String {
    match column {
        ProcessColumn::Pid => process.pid.to_string(),
        ProcessColumn::Name => process.name.clone(),
        ProcessColumn::User => user(app, process),
        ProcessColumn::Cpu => percent(process.cpu_usage),
        ProcessColumn::Memory => bytes(process.memory),
        ProcessColumn::State => process.state.clone(),
        ProcessColumn::Threads => process.thread_count.to_string(),
        ProcessColumn::Spark => spark(&app.process_cpu_history(process.pid)),
        ProcessColumn::Command => {
            if process.cmd_full.is_empty() {
                process.cmd.clone()
            } else {
                process.cmd_full.join(" ")
            }
        }
    }
}

fn user(app: &AppState, process: &ProcessInfo) -> String {
    process
        .user_id
        .as_deref()
        .map(|id| {
            id.parse::<u32>()
                .ok()
                .and_then(|uid| app.uid_to_name(uid))
                .unwrap_or_else(|| id.to_string())
        })
        .unwrap_or_else(|| "-".to_string())
}
