use super::*;

#[test]
fn command_bar_binding_replaces_the_old_search_key() {
    let bindings = Keybindings::default();
    assert_eq!(bindings.search, vec!["ctrl+f".to_string()]);
    assert!(bindings.command_palette.iter().any(|key| key == "/"));
    assert!(bindings.command_palette.iter().any(|key| key == "ctrl+p"));
}

#[test]
fn actions_persist_theme_layout_and_plugin_changes() {
    assert!(Action::SelectTheme(0).persists());
    assert!(Action::SelectLayout(0).persists());
    assert!(Action::TogglePlugin("demo".into()).persists());
    assert!(!Action::Search.persists());
}
