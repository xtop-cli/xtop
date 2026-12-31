//! Short-TTL cache for extended per-process details.
//!
//! Collecting `ProcessDetails` dominates snapshot assembly because
//! `network_usage()` opens a socket dump per process. Details are cached per
//! PID/start_time for a few seconds; one-shot commands still get fresh data
//! on their first snapshot.

use super::batch::ProcessBatch;
use super::common::MAX_OPEN_FILES_PER_PROCESS;
use super::processes::collect_one;

use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use sinf::system::{Pid, System};
use xtop_addon_api::model::{ProcessDetails, ProcessInfo};

/// Details TTL; cumulative counters may lag by at most this window in live views.
const DETAIL_TTL: Duration = Duration::from_secs(2);

struct Cached {
    start_time: u64,
    at: Instant,
    details: ProcessDetails,
}

#[derive(Default)]
pub(crate) struct DetailCache {
    entries: HashMap<u32, Cached>,
}

impl DetailCache {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    fn fresh(&self, pid: u32, start_time: u64, now: Instant) -> Option<&ProcessDetails> {
        let cached = self.entries.get(&pid)?;
        (cached.start_time == start_time && now.duration_since(cached.at) < DETAIL_TTL)
            .then_some(&cached.details)
    }

    pub(crate) fn collect(
        &mut self,
        sys: &System,
        procs: &[ProcessInfo],
        max_detailed: usize,
        max_network: usize,
        max_open_files: usize,
    ) -> Vec<ProcessDetails> {
        let now = Instant::now();
        let pending: Vec<(usize, Pid)> = procs
            .iter()
            .enumerate()
            .take(max_detailed)
            .filter_map(|(rank, info)| {
                let pid = Pid::from_u32(info.pid);
                let start_time = sys.process(pid)?.start_time();
                self.fresh(info.pid, start_time, now)
                    .is_none()
                    .then_some((rank, pid))
            })
            .collect();
        let batch = ProcessBatch::collect_pending(sys, &pending, max_network, max_open_files);
        let mut out = Vec::new();
        for info in procs.iter().take(max_detailed) {
            let pid = Pid::from_u32(info.pid);
            let Some(process) = sys.process(pid) else {
                continue;
            };
            if let Some(cached) = self.fresh(info.pid, process.start_time(), now) {
                out.push(cached.clone());
                continue;
            }
            let details = collect_one(
                process,
                batch.network(pid),
                batch.open_files(pid),
                MAX_OPEN_FILES_PER_PROCESS,
            );
            self.entries.insert(
                info.pid,
                Cached {
                    start_time: process.start_time(),
                    at: now,
                    details: details.clone(),
                },
            );
            out.push(details);
        }
        let keep: HashSet<u32> = procs.iter().take(max_detailed).map(|p| p.pid).collect();
        self.entries.retain(|pid, _| keep.contains(pid));
        out
    }
}
