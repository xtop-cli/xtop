macro_rules! widget_state_mapping {
    () => {
        // -- process mapping helpers (UX9.1) -------------------------------------
        //
        // Two additive process-row helpers: the login name for a numeric uid and
        // the recent per-process CPU samples for a small braille spark. Both have
        // defaults so implementors that do not track the data keep compiling
        // unchanged and renderers degrade to the numeric/empty fallbacks.

        /// The login name for a numeric user id, when the kernel can resolve it.
        ///
        /// `ProcessInfo::user_id` carries the numeric uid as a string; renderers
        /// map it to a human name through this method and MUST fall back to the
        /// numeric uid when `None` is returned (uid→name is a display mapping,
        /// deliberately not part of the data model). The kernel resolves names
        /// from `/etc/passwd` on unix platforms, plus Directory Services users
        /// (`dscl`) on macOS and local accounts (`Get-LocalUser`, numeric RIDs)
        /// on Windows; on platforms without those sources the map is empty and
        /// every uid yields `None`. The default `None`
        /// reproduces the numeric fallback for implementors that do not resolve
        /// names.
        fn uid_to_name(&self, _uid: u32) -> Option<String> {
            None
        }

        /// Recent CPU-usage samples (percent of one logical core) for one
        /// process, oldest → newest.
        ///
        /// The kernel feeds one sample per tick per process from the visible
        /// (sorted, capped) process list and bounds the storage: at most
        /// `XTOP_MAX_PROCESSES` pids plus a margin are tracked, ~30 samples per
        /// pid, and the oldest pid is evicted first when the pid cap is reached,
        /// so memory stays flat. Returns an owned, empty `Vec` for unknown or
        /// untracked pids (a freshly seen pid needs ~1 tick before its first
        /// sample lands) — renderers draw nothing for an empty series. The
        /// default is an empty series for implementors that do not track it.
        fn process_cpu_history(&self, _pid: u32) -> Vec<f64> {
            Vec::new()
        }
    };
}

pub(super) use widget_state_mapping;
