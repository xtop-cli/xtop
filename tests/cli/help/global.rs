use crate::support::help;

#[test]
fn global_help_lists_only_top_level_commands() {
    let out = help(&["--help"]);
    assert!(out.status.success());
    assert!(out.stderr.is_empty());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.starts_with("xtop - cross-platform TUI system monitor"));
    for command in [
        "status [section]",
        "processes [options]",
        "watch [options]",
        "info",
        "doctor",
        "completions <shell>",
        "update [options]",
        "theme",
        "layout",
        "addon",
        "config",
        "plugin",
        "effect",
        "widget",
        "extension",
        "--change-theme <theme>",
        "--gen-config",
        "--version",
        "-h, --help",
    ] {
        assert!(stdout.contains(command), "missing help entry: {command}");
    }
    for nested in [
        "theme list",
        "theme download",
        "layout download",
        "config download",
        "addon list",
        "plugin install",
        "widget install",
    ] {
        assert!(
            !stdout.contains(nested),
            "global help repeats nested command: {nested}"
        );
    }
}
