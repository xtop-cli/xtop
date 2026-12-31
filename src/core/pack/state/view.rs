macro_rules! widget_state_view {
    () => {
        // -- view/control state ---------------------------------------------------

        fn search_query(&self) -> &str;
        fn process_selected_pid(&self) -> Option<u32>;
        fn process_sort_label(&self) -> &str;

        /// Whether the active process sorting is descending.
        ///
        /// The processes widget draws a direction marker on the sorted column
        /// header (`▼` descending, `▲` ascending) from this flag, mirroring the
        /// `cycle_sort` key semantics of the kernel (each sort key press toggles
        /// the direction of the current column before advancing to the next
        /// column, which starts descending). The default `false` (ascending)
        /// reproduces the pre-direction behavior for implementors that do not
        /// track a direction; the kernel returns its live flag.
        fn process_sort_desc(&self) -> bool {
            false
        }

        fn layout_name(&self) -> &str;
        fn is_searching(&self) -> bool;
        fn fullscreen_label(&self) -> Option<&str>;
        fn sys_info(&self) -> SystemInfo;

        /// The process rows the processes widget draws: the shared per-tick
        /// sample filtered by the active search query and sorted by the user's
        /// chosen column. Selection is anchored by PID, so highlight and the
        /// kill action always agree on the same row.
        fn process_view(&self) -> Vec<&ProcessInfo>;
    };
}

pub(super) use widget_state_view;
