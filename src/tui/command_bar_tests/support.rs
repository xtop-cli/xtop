use crate::bootstrap::base_layout_defs;
use crate::core::config::Config;
use crate::core::providers::sinf::SinfProvider;
use crate::core::state::AppState;
use crate::core::theme::Theme;

pub(super) fn state() -> AppState {
    let theme = Theme {
        name: "test".into(),
        background: [0, 0, 0],
        foreground: [255, 255, 255],
        palette: [[0, 0, 0]; 16],
    };
    AppState::new(
        Box::new(SinfProvider::new()),
        vec![theme],
        Config::default(),
        base_layout_defs(),
    )
}
