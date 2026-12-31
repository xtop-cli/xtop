//! Mapping and metadata setters on `TinyState`.

use super::state::TinyState;

impl TinyState {
    /// Register a uid→login-name mapping for `uid_to_name`.
    pub fn with_uid(mut self, uid: u32, name: &str) -> Self {
        self.uid_map.insert(uid, name.to_string());
        self
    }

    /// Register a per-process cpu history (oldest → newest, percent of one
    /// logical core) for `process_cpu_history`.
    pub fn with_proc_cpu(mut self, pid: u32, series: &[f64]) -> Self {
        self.proc_cpu.insert(pid, series.to_vec());
        self
    }

    /// Set the snapshot's CPU model (title/spec-line data).
    pub fn set_cpu_model(&mut self, model: Option<&str>) {
        self.snap.sys_info.cpu_model = model.map(str::to_string);
    }

    /// Set the snapshot's package power in watts (`None` hides power UI).
    pub fn set_package_power(&mut self, watts: Option<f64>) {
        self.snap.sys_info.package_power_w = watts;
    }
}
