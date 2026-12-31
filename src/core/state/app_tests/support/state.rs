use crate::core::config::Config;
use crate::core::layout::{Direction, LayoutDef, LayoutNode};
use crate::core::state::app::AppState;
use crate::core::theme::Theme;

pub(crate) fn test_state(defs: Vec<LayoutDef>) -> AppState {
    let theme = Theme {
        name: "test".into(),
        background: [0, 0, 0],
        foreground: [255, 255, 255],
        palette: [[0, 0, 0]; 16],
    };
    AppState::new(
        Box::new(crate::core::providers::sinf::SinfProvider::new()),
        vec![theme],
        Config::default(),
        defs,
    )
}

pub(crate) fn simple_layout(name: &str) -> LayoutDef {
    LayoutDef {
        name: name.into(),
        root: LayoutNode::Split {
            direction: Direction::Vertical,
            areas: vec![],
        },
    }
}
