//! Per-PID cache for static `ProcessInfo` fields.
//!
//! `environ`, command lines, executable/cwd paths and user ids rarely change;
//! converting them from sinf's OsString slices on every tick was a large part
//! of snapshot assembly. Entries are keyed by PID and invalidated when
//! `start_time` changes (PID reuse or restart).

mod entry;

use std::collections::{HashMap, HashSet};

use entry::Entry;
use sinf::system::{Pid, Process};
use xtop_addon_api::model::ProcessInfo;

#[derive(Default)]
pub(super) struct ProcessCache {
    entries: HashMap<u32, Entry>,
}

impl ProcessCache {
    pub(super) fn new() -> Self {
        Self::default()
    }

    pub(super) fn rows(&mut self, refs: &[(&Pid, &Process)], now: u64) -> Vec<ProcessInfo> {
        let rows = refs
            .iter()
            .map(|(pid, process)| {
                let key = pid.as_u32();
                let start = process.start_time();
                let missing = self
                    .entries
                    .get(&key)
                    .is_none_or(|entry| entry.start_time != start);
                if missing {
                    self.entries.insert(key, Entry::capture(process));
                }
                self.entries
                    .get(&key)
                    .expect("entry inserted above")
                    .row(key, process, now)
            })
            .collect();
        let keep: HashSet<u32> = refs.iter().map(|(pid, _)| pid.as_u32()).collect();
        self.entries.retain(|pid, _| keep.contains(pid));
        rows
    }
}
