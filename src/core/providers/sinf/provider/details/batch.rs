//! Batch process queries shared by the live cache and the test helper.

use std::collections::HashMap;
use std::path::PathBuf;

use sinf::system::{Pid, ProcessNetwork, System};

use crate::core::providers::sinf::platform;

/// Open files and TCP usage for the selected processes.
pub(crate) struct ProcessBatch {
    open_files: HashMap<Pid, Vec<PathBuf>>,
    network: HashMap<Pid, ProcessNetwork>,
}

impl ProcessBatch {
    /// Query open files and TCP usage for the pending `(rank, pid)` rows.
    pub(crate) fn collect_pending(
        sys: &System,
        pending: &[(usize, Pid)],
        max_network: usize,
        max_open_files: usize,
    ) -> Self {
        let network_pids: Vec<Pid> = pending
            .iter()
            .filter(|(rank, _)| *rank < max_network)
            .map(|(_, pid)| *pid)
            .collect();
        let open_pids: Vec<Pid> = pending
            .iter()
            .filter(|(rank, _)| *rank < max_open_files)
            .map(|(_, pid)| *pid)
            .collect();
        let open_files = if platform::open_files_supported() {
            sys.open_files_lists(&open_pids)
        } else {
            HashMap::new()
        };
        Self {
            open_files,
            network: sys.process_network_usages(&network_pids),
        }
    }

    pub(crate) fn open_files(&self, pid: Pid) -> &[PathBuf] {
        self.open_files.get(&pid).map_or(&[][..], Vec::as_slice)
    }

    pub(crate) fn network(&self, pid: Pid) -> Option<&ProcessNetwork> {
        self.network.get(&pid)
    }
}
