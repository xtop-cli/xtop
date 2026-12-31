macro_rules! widget_state_options {
    () => {
        // -- layout-driven display options (DR-UX1) ------------------------------
        //
        // Display discrimination is configured per widget instance in the layout
        // file (an `options` JSON object on the widget node, passthrough through
        // the `xtop-layout` model). The kernel feeds those options back to
        // renderers through the two methods below instead of changing renderer
        // signatures, so pack/plugin registration stays name-keyed and stable.
        // Both default to today's behavior: renderers that do not ask never see
        // a difference when no options are present.

        /// Number of logical processors the host reports.
        ///
        /// Used by renderers to normalize a per-process (or per-core) CPU usage
        /// — a fraction of one logical core — into a percentage of the whole
        /// machine's CPU (`CpuBasis::Total` display). The default `1` reproduces
        /// the pre-DR-UX1 behavior for renderers that ignore the method; the
        /// kernel implements it from the host's actual processor count
        /// (`available_parallelism`).
        fn logical_core_count(&self) -> usize {
            1
        }

        /// The `options` object of the widget currently being rendered.
        ///
        /// Per DR-UX1 the kernel sets this around each widget render call from
        /// the layout node that named the widget; `None` when the node carries no
        /// `options` object (or the widget is rendered outside a layout node,
        /// e.g. fullscreen without a matching node). Renderers MUST treat `None`
        /// as "default behavior" and may refine their output only from the keys
        /// they document; unknown keys are ignored. The value is never `null`.
        ///
        /// Read-only: renderers must never mutate state or cache a returned
        /// reference past the render call — it is only valid while the widget is
        /// being rendered.
        fn widget_options(&self) -> Option<&serde_json::Value> {
            None
        }
    };
}

pub(super) use widget_state_options;
