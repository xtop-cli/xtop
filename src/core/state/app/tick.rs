//! Tick sampling and snapshot cache accessors for [`AppState`].

use super::AppState;
use xtop_addon_api::model::SystemSnapshot;

impl AppState {
    pub fn on_tick(&mut self) {
        self.provider.refresh_all();
        self.tick_count += 1.0;
        let info = self.provider.system_info();
        if !info.hostname.is_empty() {
            self.sys_info = info;
        }
        let x = self.tick_count;
        let snap = self.provider.snapshot();

        if snap.cpus.len() != self.history.cpu.len() {
            self.history.reset_cpu(snap.cpus.len());
        }
        for (i, cpu) in snap.cpus.iter().enumerate() {
            self.history.push_cpu(i, x, cpu.usage);
        }

        self.history.push_mem(x, snap.memory.percent);

        // Network history tracks *rates* (bytes/s), not cumulative counters,
        // so the chart shows throughput over time.
        let total_rx_speed: f64 = snap.networks.iter().map(|n| n.rx_speed).sum();
        let total_tx_speed: f64 = snap.networks.iter().map(|n| n.tx_speed).sum();
        self.history.push_net(x, total_rx_speed, total_tx_speed);

        // Disk throughput (bytes/s) aggregated across disks, and the
        // 1-minute load average (UX8.3 data surface). Same bounded pattern.
        let total_disk_read: f64 = snap.disk_io.iter().map(|d| d.read_speed).sum();
        let total_disk_write: f64 = snap.disk_io.iter().map(|d| d.write_speed).sum();
        self.history.push_disk(x, total_disk_read, total_disk_write);
        // Unavailable load average (Windows) stays out of the chart history.
        if snap.load_avg.one.is_finite() {
            self.history.push_load(x, snap.load_avg.one);
        }

        // Per-process CPU samples (UX9.1): one per visible (sorted + capped)
        // process per tick. Bounded in the history struct itself, so memory
        // stays flat regardless of churn.
        for proc in &snap.processes {
            self.proc_cpu_history.push(proc.pid, proc.cpu_usage);
        }

        // Cache the sample for every widget and action in this frame.
        self.last_snapshot = Some(snap);

        // Let plugins tick
        let _ = self.with_plugin_manager_mut(|mgr, this| {
            mgr.tick_all(this);
        });
        self.refresh_plugin_widgets();
    }

    /// The current sample (one per tick). Widgets and process actions read
    /// this instead of resampling the system every frame.
    pub fn snapshot_cache(&self) -> Option<&SystemSnapshot> {
        self.last_snapshot.as_ref()
    }

    /// Full current snapshot. Prefer [`AppState::snapshot_cache`] in render
    /// paths; this forces a fresh system sample (used by plugin processes).
    pub fn snapshot(&self) -> SystemSnapshot {
        self.last_snapshot
            .clone()
            .unwrap_or_else(|| self.provider.snapshot())
    }
}
