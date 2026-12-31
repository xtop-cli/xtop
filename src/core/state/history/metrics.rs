use std::collections::VecDeque;

pub struct MetricsHistory {
    pub cpu: Vec<VecDeque<(f64, f64)>>,
    pub mem: VecDeque<(f64, f64)>,
    pub net_rx: VecDeque<(f64, f64)>,
    pub net_tx: VecDeque<(f64, f64)>,
    /// Aggregate disk read rate (bytes/s across all disks).
    pub disk_read: VecDeque<(f64, f64)>,
    /// Aggregate disk write rate (bytes/s across all disks).
    pub disk_write: VecDeque<(f64, f64)>,
    /// 1-minute load average (chart series for `load_avg.one`).
    pub load: VecDeque<(f64, f64)>,
    pub(super) max_points: usize,
}

impl MetricsHistory {
    pub fn new(max_points: usize) -> Self {
        Self {
            cpu: Vec::new(),
            mem: VecDeque::with_capacity(max_points),
            net_rx: VecDeque::with_capacity(max_points),
            net_tx: VecDeque::with_capacity(max_points),
            disk_read: VecDeque::with_capacity(max_points),
            disk_write: VecDeque::with_capacity(max_points),
            load: VecDeque::with_capacity(max_points),
            max_points,
        }
    }

    #[cfg(test)]
    pub fn set_max_points(&mut self, max: usize) {
        self.max_points = max;
        self.mem.truncate(max);
        self.mem.shrink_to_fit();
        self.net_rx.truncate(max);
        self.net_rx.shrink_to_fit();
        self.net_tx.truncate(max);
        self.net_tx.shrink_to_fit();
        self.disk_read.truncate(max);
        self.disk_read.shrink_to_fit();
        self.disk_write.truncate(max);
        self.disk_write.shrink_to_fit();
        self.load.truncate(max);
        self.load.shrink_to_fit();
        for h in &mut self.cpu {
            h.truncate(max);
            h.shrink_to_fit();
        }
    }
}
