use crate::support::help;

#[test]
fn group_help_is_scoped_to_the_group() {
    let theme = help(&["theme", "--help"]);
    assert!(theme.status.success());
    let theme = String::from_utf8_lossy(&theme.stdout);
    assert!(theme.starts_with("xtop theme - "));
    assert!(theme.contains("download <theme|--all>"));
    assert!(!theme.contains("layout download"));

    let layout = help(&["layout", "--help"]);
    assert!(layout.status.success());
    let layout = String::from_utf8_lossy(&layout.stdout);
    assert!(layout.starts_with("xtop layout - "));
    assert!(layout.contains("check <file>"));

    let config = help(&["config", "--help"]);
    assert!(config.status.success());
    let config = String::from_utf8_lossy(&config.stdout);
    assert!(config.contains("download <name|--all>"));
    assert!(config.contains("get <key.path>"));
    assert!(config.contains("set <key.path> <value>"));

    let addon = help(&["addon", "--help"]);
    assert!(addon.status.success());
    let addon = String::from_utf8_lossy(&addon.stdout);
    assert!(addon.contains("install <name|--all>"));
    assert!(addon.contains("inspect <id>"));
    assert!(addon.contains("actions [id]"));
    assert!(addon.contains("run <id> <action>"));

    let plural = help(&["layouts", "--help"]);
    assert!(plural.status.success());
    assert!(String::from_utf8_lossy(&plural.stdout).contains("xtop layout - "));

    for kind in ["plugin", "effect", "widget", "extension"] {
        let group = help(&[kind, "--help"]);
        assert!(group.status.success());
        let group = String::from_utf8_lossy(&group.stdout);
        assert!(group.contains(&format!(
            "xtop {kind} - install and manage runtime {kind} addons"
        )));
        assert!(group.contains("install <path|git-url>"));
        assert!(group.contains("remove <id>"));
    }
}
