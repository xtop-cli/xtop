//! CLI compatibility, help and usage-error tests.

use crate::support::{help, xtop};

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

#[test]
fn subcommand_help_lists_its_own_arguments() {
    for (args, expected) in [
        (vec!["theme", "set", "--help"], "xtop theme set <theme>"),
        (
            vec!["theme", "download", "--help"],
            "xtop theme download <theme>",
        ),
        (vec!["layout", "set", "--help"], "xtop layout set <layout>"),
        (
            vec!["layout", "download", "--help"],
            "xtop layout download <layout>",
        ),
        (
            vec!["layout", "check", "--help"],
            "xtop layout check <file.jsonc|file.json>",
        ),
        (
            vec!["addon", "install", "--help"],
            "xtop addon install <name>",
        ),
        (
            vec!["addon", "inspect", "--help"],
            "xtop addon inspect <id>",
        ),
        (
            vec!["addon", "actions", "--help"],
            "xtop addon actions [id]",
        ),
        (
            vec!["addon", "run", "--help"],
            "xtop addon run <id> <action>",
        ),
        (
            vec!["config", "download", "--help"],
            "xtop config download <name>",
        ),
        (
            vec!["config", "get", "--help"],
            "xtop config get <key.path>",
        ),
        (
            vec!["config", "set", "--help"],
            "xtop config set <key.path> <value>",
        ),
        (vec!["theme", "show", "--help"], "xtop theme show <theme>"),
        (
            vec!["layout", "show", "--help"],
            "xtop layout show <layout>",
        ),
        (vec!["status", "--help"], "xtop status"),
        (vec!["processes", "--help"], "xtop processes"),
        (vec!["watch", "--help"], "xtop watch"),
        (vec!["info", "--help"], "xtop info"),
        (vec!["doctor", "--help"], "xtop doctor"),
        (vec!["completions", "--help"], "xtop completions"),
        (vec!["update", "--help"], "xtop update"),
        (
            vec!["plugin", "install", "--help"],
            "xtop plugin install <path|git-url>",
        ),
        (
            vec!["effect", "install", "--help"],
            "xtop effect install <path|git-url>",
        ),
        (vec!["widget", "list", "--help"], "xtop widget list"),
        (
            vec!["extension", "remove", "--help"],
            "xtop extension remove <id>",
        ),
    ] {
        let out = help(&args);
        assert!(out.status.success(), "help failed for {args:?}");
        assert!(
            String::from_utf8_lossy(&out.stdout).contains(expected),
            "missing '{expected}' in help for {args:?}"
        );
    }

    let theme = help(&["--change-theme", "--help"]);
    assert!(theme.status.success());
    assert!(String::from_utf8_lossy(&theme.stdout).contains("xtop --change-theme <theme>"));

    let gen = help(&["--gen-config", "--help"]);
    assert!(gen.status.success());
    assert!(String::from_utf8_lossy(&gen.stdout).contains("xtop --gen-config"));
}

#[test]
fn unknown_flags_are_usage_errors_not_tui() {
    for flag in ["--ram", "-x"] {
        let out = xtop().arg(flag).output().expect("run unknown flag");
        assert_eq!(out.status.code(), Some(2), "flag {flag} must fail");
        assert!(
            out.stdout.is_empty(),
            "unknown flag {flag} must not enter the TUI"
        );
        assert!(String::from_utf8_lossy(&out.stderr).contains("unknown option"));
    }
}

#[test]
fn usage_errors_exit_with_status_two() {
    for args in [
        vec!["plugin", "install"],
        vec!["effect", "install"],
        vec!["widget", "unknown"],
        vec!["extension", "remove"],
        vec!["layout", "check"],
        vec!["layout", "unknown"],
        vec!["theme", "set"],
        vec!["theme", "download"],
        vec!["layout", "set"],
        vec!["config", "download"],
        vec!["--change-theme"],
        vec!["--gen-config", "extra"],
        vec!["--ram"],
        vec!["-x"],
        vec!["status", "--bogus"],
        vec!["status", "unknown"],
        vec!["status", "memory", "cpu"],
        vec!["completions", "unknown"],
        vec!["update", "--bogus"],
        vec!["update", "--method", "unknown"],
    ] {
        let out = xtop().args(&args).output().expect("run usage error");
        assert_eq!(
            out.status.code(),
            Some(2),
            "expected usage error for {args:?}"
        );
        assert!(String::from_utf8_lossy(&out.stderr).contains("Usage:"));
    }
}

#[test]
fn version_prints_the_package_version() {
    let out = xtop().arg("--version").output().expect("run --version");
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        format!("xtop {}", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn completions_are_available_for_common_shells() {
    for shell in ["bash", "zsh", "fish", "powershell"] {
        let out = xtop()
            .args(["completions", shell])
            .output()
            .expect("run completions");
        assert!(out.status.success(), "completions failed for {shell}");
        assert!(
            String::from_utf8_lossy(&out.stdout).contains("xtop"),
            "completion output missing xtop for {shell}"
        );
    }
}
