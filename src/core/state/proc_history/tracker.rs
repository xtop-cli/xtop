use std::collections::HashMap;
use std::collections::VecDeque;

/// Default `XTOP_MAX_PROCESSES` cap, mirroring the sinf provider.
const DEFAULT_MAX_PROCESSES: usize = 200;
/// Churn margin added to the process cap for the tracked-pid bound.
const PID_MARGIN: usize = 40;
/// Samples kept per pid (oldest dropped first).
const MAX_SAMPLES: usize = 30;

pub struct ProcessCpuHistory {
    samples: HashMap<u32, VecDeque<f64>>,
    /// First-seen pid order, for FIFO eviction of the oldest tracked pid.
    order: VecDeque<u32>,
    max_pids: usize,
    max_samples: usize,
}

impl Default for ProcessCpuHistory {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessCpuHistory {
    /// Tracked-pid cap = `XTOP_MAX_PROCESSES` (default 200) + margin.
    pub fn new() -> Self {
        let max_pids = std::env::var("XTOP_MAX_PROCESSES")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(DEFAULT_MAX_PROCESSES)
            .max(1)
            .saturating_add(PID_MARGIN);
        Self::new_with_limits(max_pids, MAX_SAMPLES)
    }

    /// Bounds are injectable (tests pin the eviction behavior directly).
    pub(super) fn new_with_limits(max_pids: usize, max_samples: usize) -> Self {
        Self {
            samples: HashMap::new(),
            order: VecDeque::new(),
            max_pids,
            max_samples,
        }
    }

    /// Record one CPU-usage sample for a pid (called once per tick for every
    /// process in the visible list).
    pub fn push(&mut self, pid: u32, cpu_usage: f64) {
        if let Some(ring) = self.samples.get_mut(&pid) {
            if ring.len() >= self.max_samples {
                ring.pop_front();
            }
            ring.push_back(cpu_usage);
            return;
        }
        if self.order.len() >= self.max_pids {
            if let Some(evicted) = self.order.pop_front() {
                self.samples.remove(&evicted);
            }
        }
        self.order.push_back(pid);
        let mut ring = VecDeque::with_capacity(self.max_samples.min(8));
        ring.push_back(cpu_usage);
        self.samples.insert(pid, ring);
    }

    /// Owned copy of the samples for a pid, oldest → newest. Empty for
    /// unknown/evicted pids.
    pub fn history(&self, pid: u32) -> Vec<f64> {
        self.samples
            .get(&pid)
            .map(|ring| ring.iter().copied().collect())
            .unwrap_or_default()
    }

    /// Number of tracked pids.
    #[cfg(test)]
    pub(super) fn len(&self) -> usize {
        self.order.len()
    }
}
