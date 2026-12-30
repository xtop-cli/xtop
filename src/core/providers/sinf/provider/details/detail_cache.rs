//! Short-TTL cache for extended per-process details.
//!
//! Collecting `ProcessDetails` dominates snapshot assembly because
//! `network_usage()` opens a socket dump per process. Details are cached per
//! PID/start_time for a few seconds; one-shot commands still get fresh data
//! on their first snapshot.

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

    pub(crate) fn collect(
        &mut self,
        sys: &System,
        procs: &[ProcessInfo],
        max_detailed: usize,
        max_network: usize,
        max_open_files: usize,
    ) -> Vec<ProcessDetails> {
        let now = Instant::now();
        let mut out = Vec::new();
        for (rank, info) in procs.iter().enumerate() {
            if rank >= max_detailed {
                break;
            }
            let Some(process) = sys.process(Pid::from_u32(info.pid)) else {
                continue;
            };
            let start_time = process.start_time();
            if let Some(cached) = self.entries.get(&info.pid) {
                if cached.start_time == start_time && now.duration_since(cached.at) < DETAIL_TTL {
                    out.push(cached.details.clone());
                    continue;
                }
            }
            let details = collect_one(
                process,
                rank < max_network,
                rank < max_open_files,
                MAX_OPEN_FILES_PER_PROCESS,
            );
            let start_time = process.start_time();
            self.entries.insert(
                info.pid,
                Cached {
                    start_time,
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
