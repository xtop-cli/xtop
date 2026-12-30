use std::collections::VecDeque;

use super::metrics::MetricsHistory;

impl MetricsHistory {
    pub fn push_cpu(&mut self, cpu_id: usize, x: f64, y: f64) {
        if cpu_id >= self.cpu.len() {
            self.cpu
                .resize(cpu_id + 1, VecDeque::with_capacity(self.max_points));
        }
        let h = &mut self.cpu[cpu_id];
        if h.len() >= self.max_points {
            h.pop_front();
        }
        h.push_back((x, y));
    }

    pub fn push_mem(&mut self, x: f64, y: f64) {
        if self.mem.len() >= self.max_points {
            self.mem.pop_front();
        }
        self.mem.push_back((x, y));
    }

    pub fn push_net(&mut self, x: f64, rx: f64, tx: f64) {
        if self.net_rx.len() >= self.max_points {
            self.net_rx.pop_front();
            self.net_tx.pop_front();
        }
        self.net_rx.push_back((x, rx));
        self.net_tx.push_back((x, tx));
    }

    /// Push aggregate disk throughput (bytes/s, summed across disks). Both
    /// series share the same bound as the other histories.
    pub fn push_disk(&mut self, x: f64, read_rate: f64, write_rate: f64) {
        if self.disk_read.len() >= self.max_points {
            self.disk_read.pop_front();
            self.disk_write.pop_front();
        }
        self.disk_read.push_back((x, read_rate));
        self.disk_write.push_back((x, write_rate));
    }

    /// Push the 1-minute load average (`load_avg.one`).
    pub fn push_load(&mut self, x: f64, one: f64) {
        if self.load.len() >= self.max_points {
            self.load.pop_front();
        }
        self.load.push_back((x, one));
    }

    pub fn reset_cpu(&mut self, count: usize) {
        self.cpu = vec![VecDeque::with_capacity(self.max_points); count];
    }
}
