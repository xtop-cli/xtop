use crate::support::help;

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
