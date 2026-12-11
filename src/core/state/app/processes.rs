//! Process view: sorted/filtered rows, selection, sorting and kill actions
//! for [`AppState`].

use super::AppState;
use crate::core::plugin_contract::model::{ProcessInfo, SystemSnapshot};

impl AppState {
    /// The process rows the UI shows: search filter + user sort, applied to
    /// one shared sample. Single source of truth for the processes widget and
    /// the Up/Down/Kill actions (selection is anchored by PID).
    ///
    /// The order honors [`AppState::process_sort_desc`]: descending puts the
    /// largest values first for CPU/Memory and Z-A for PID/Name, ascending
    /// the reverse. Descending is the default (classic boot order: CPU and
    /// Memory high-first).
    pub fn sorted_processes<'a>(&'a self, snap: &'a SystemSnapshot) -> Vec<&'a ProcessInfo> {
        crate::core::state::select_processes(
            snap,
            self.process_sort,
            self.process_sort_desc,
            &self.search_query,
            0,
        )
    }

    /// Kill a process by PID. Returns true if the signal was sent.
    pub fn kill_process_by_pid(&mut self, pid: u32) -> bool {
        self.provider.kill_process(pid)
    }

    pub fn process_select_next(&mut self) {
        self.move_process_selection(1);
    }

    pub fn process_select_prev(&mut self) {
        self.move_process_selection(-1);
    }

    fn move_process_selection(&mut self, dir: i32) {
        let Some(snap) = self.snapshot_cache() else {
            return;
        };
        let view = self.sorted_processes(snap);
        if view.is_empty() {
            return;
        }
        let n = view.len() as i32;
        let pos = self
            .process_selected_pid
            .and_then(|pid| view.iter().position(|p| p.pid == pid))
            .unwrap_or(0) as i32;
        let next = (pos + dir).rem_euclid(n);
        self.process_selected_pid = Some(view[next as usize].pid);
    }

    /// Cycle the process sort (the `s` key / "Sort" palette entry).
    ///
    /// Each press alternates between the two phases of the current column,
    /// so the full cycle covers every (column, direction) pair:
    ///
    /// 1. A descending column is toggled to ascending (first press = flip the
    ///    order on the current column, e.g. boot CPU% desc → CPU% asc);
    /// 2. an ascending column advances to the next column (CPU% → Mem →
    ///    PID → Name), which starts descending (next press = move on,
    ///    descending first — the boot default).
    ///
    /// The column order itself is unchanged from the pre-direction cycle.
    pub fn cycle_sort(&mut self) {
        if self.process_sort_desc {
            self.process_sort_desc = false;
        } else {
            self.process_sort = self.process_sort.next();
            self.process_sort_desc = true;
        }
        self.process_selected_pid = None;
    }
}
