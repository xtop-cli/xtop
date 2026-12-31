use crate::core::config::keybinding::Action;

use super::support::state;

#[test]
fn effects_and_widget_previews_are_selectable() {
    let mut state = state();
    state.execute_action(&Action::SelectEffect(Some("effect-fixture".into())));
    assert_eq!(state.effect.as_deref(), Some("effect-fixture"));
    assert!(state.notice.is_some());
    state.execute_action(&Action::PreviewWidget("widget-fixture".into()));
    assert_eq!(state.preview_widget.as_deref(), Some("widget-fixture"));
    state.preview_widget = None;
    state.execute_action(&Action::SelectEffect(None));
    assert!(state.effect.is_none());
}
