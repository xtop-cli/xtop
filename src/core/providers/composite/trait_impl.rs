use crate::core::plugins::runtime::SystemDataProvider;
use xtop_addon_api::model::*;

use super::provider::CompositeProvider;

impl SystemDataProvider for CompositeProvider {
    fn refresh_all(&mut self) {
        self.primary.refresh_all();
        for extra in &mut self.extras {
            extra.refresh_all();
        }
    }

    fn snapshot(&self) -> SystemSnapshot {
        let mut snapshot = self.primary.snapshot();
        if snapshot.disk_io.is_empty() {
            snapshot.disk_io = self.disk_io();
        }
        if snapshot.batteries.is_empty() {
            snapshot.batteries = self.batteries();
        }
        if snapshot.gpus.is_empty() {
            snapshot.gpus = self.gpu_info();
        }
        if snapshot.sys_info.hostname.is_empty() {
            snapshot.sys_info = self.system_info();
        }
        snapshot
    }

    fn disk_io(&self) -> Vec<DiskIOInfo> {
        self.first_non_empty(|| self.primary.disk_io(), |e| e.disk_io())
    }

    fn batteries(&self) -> Vec<BatteryInfo> {
        self.first_non_empty(|| self.primary.batteries(), |e| e.batteries())
    }

    fn gpu_info(&self) -> Vec<GpuInfo> {
        self.first_non_empty(|| self.primary.gpu_info(), |e| e.gpu_info())
    }

    fn system_info(&self) -> SystemInfo {
        let primary = self.primary.system_info();
        if !primary.hostname.is_empty() {
            return primary;
        }
        for extra in &self.extras {
            let val = extra.system_info();
            if !val.hostname.is_empty() {
                return val;
            }
        }
        primary
    }

    fn kill_process(&self, pid: u32) -> bool {
        if self.primary.kill_process(pid) {
            return true;
        }
        for extra in &self.extras {
            if extra.kill_process(pid) {
                return true;
            }
        }
        false
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn add_extras(&mut self, extras: Vec<Box<dyn SystemDataProvider>>) {
        self.extras = extras;
    }
}
