macro_rules! widget_state_history {
    () => {
        // -- history (for chart widgets) ------------------------------------------

        fn cpu_history(&self) -> &[VecDeque<(f64, f64)>];
        fn mem_history(&self) -> &VecDeque<(f64, f64)>;
        fn net_rx_history(&self) -> &VecDeque<(f64, f64)>;
        fn net_tx_history(&self) -> &VecDeque<(f64, f64)>;

        /// Summed disk **read** rate history (bytes/s, aggregate across disks).
        ///
        /// `(x, y)` pairs in the same shape as [`Self::net_rx_history`]; the
        /// default is an empty history for renderers/implementors that do not
        /// track it yet.
        fn disk_read_history(&self) -> &VecDeque<(f64, f64)> {
            static EMPTY: std::sync::LazyLock<VecDeque<(f64, f64)>> =
                std::sync::LazyLock::new(VecDeque::new);
            &EMPTY
        }

        /// Summed disk **write** rate history (bytes/s, aggregate across disks).
        ///
        /// `(x, y)` pairs in the same shape as [`Self::net_tx_history`]; the
        /// default is an empty history for renderers/implementors that do not
        /// track it yet.
        fn disk_write_history(&self) -> &VecDeque<(f64, f64)> {
            static EMPTY: std::sync::LazyLock<VecDeque<(f64, f64)>> =
                std::sync::LazyLock::new(VecDeque::new);
            &EMPTY
        }

        /// 1-minute load-average history.
        ///
        /// `(x, y)` pairs in the same shape as [`Self::mem_history`]; y is the
        /// 1-minute load average (`SystemSnapshot::load_avg.one`). The default
        /// is an empty history for renderers/implementors that do not track it
        /// yet.
        fn load_history(&self) -> &VecDeque<(f64, f64)> {
            static EMPTY: std::sync::LazyLock<VecDeque<(f64, f64)>> =
                std::sync::LazyLock::new(VecDeque::new);
            &EMPTY
        }
    };
}

pub(super) use widget_state_history;
