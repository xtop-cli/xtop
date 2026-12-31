//! SystemDataProvider implementation.

use super::SinfProvider;
use crate::core::plugins::runtime::SystemDataProvider;
use sinf::system::{get_current_pid, Pid, Signal};
use xtop_addon_api::model::*;

impl SinfProvider {
    /// Block until the deferred Windows GPU load finishes (no-op on
    /// platforms that load GPUs synchronously).
    pub fn ensure_gpus_ready(&mut self) {
        self.gpus.ensure_ready();
    }
}

impl SystemDataProvider for SinfProvider {
    fn refresh_all(&mut self) {
        self.refresh_impl();
    }

    fn snapshot(&self) -> SystemSnapshot {
        self.build_snapshot()
    }

    fn disk_io(&self) -> Vec<DiskIOInfo> {
        self.disk_io_inner()
    }

    fn system_info(&self) -> SystemInfo {
        self.cached_sys_info.clone()
    }

    fn kill_process(&self, pid: u32) -> bool {
        let Some(process) = self.sys.process(Pid::from(pid as usize)) else {
            return false;
        };
        let current_uid = self
            .sys
            .process(get_current_pid().unwrap_or(Pid::from(0)))
            .and_then(|process| process.user_id());
        let target_uid = process.user_id();
        match (current_uid, target_uid) {
            (Some(current), Some(target)) if current == target => {
                process.kill_with(Signal::Term).unwrap_or(false)
            }
            (Some(_), Some(_)) => false,
            _ => process.kill_with(Signal::Term).unwrap_or(false),
        }
    }

    fn batteries(&self) -> Vec<BatteryInfo> {
        self.batteries.clone()
    }

    fn gpu_info(&self) -> Vec<GpuInfo> {
        self.gpu_info_inner()
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
