macro_rules! widget_state_theme {
    () => {
        // -- theme ---------------------------------------------------------------

        fn theme_name(&self) -> &str;
        fn theme_fg(&self) -> &[u8; 3];
        fn theme_bg(&self) -> &[u8; 3];
        fn theme_palette(&self) -> &[[u8; 3]; 16];
        fn alerts(&self) -> AlertThresholds;

        // -- glyph style (resolved: global, honouring per-widget overrides) ------

        fn charset(&self, widget: &str) -> ChartCharset;
        fn borders(&self, widget: &str) -> WidgetBorders;
    };
}

pub(super) use widget_state_theme;
