use std::path::PathBuf;

use crate::core::plugins::runtime::capability::PluginCapability;
use crate::core::plugins::runtime::context::PluginContext;
use crate::core::plugins::runtime::host::HostState;
use crate::core::plugins::runtime::PluginError;
use xtop_addon_api::model::ProcessInfo;

/// Minimal `ProcessInfo` with only pid/cpu set.
pub(super) fn process(pid: u32, cpu_usage: f64) -> ProcessInfo {
    ProcessInfo {
        pid,
        name: String::new(),
        cpu_usage,
        memory: 0,
        user_id: None,
        state: String::new(),
        cmd: String::new(),
        exe_path: None,
        parent_pid: None,
        cmd_full: vec![],
        start_time: 0,
        run_time: 0,
        effective_user_id: None,
        group_id: None,
        cwd: None,
        thread_count: 0,
        open_files: 0,
        open_files_limit: 0,
        disk_total_read_bytes: 0,
        disk_total_write_bytes: 0,
        environ: vec![],
        session_id: None,
    }
}

pub(super) fn ctx(host: &mut dyn HostState, caps: Vec<PluginCapability>) -> PluginContext<'_> {
    PluginContext::new(host, PathBuf::from("/tmp/xtop-plugin-test"), caps)
}

pub(super) fn deny_err(err: PluginError) -> String {
    match err {
        PluginError::Recoverable(msg) => msg,
        other => panic!("expected Recoverable capability denial, got: {other:?}"),
    }
}
