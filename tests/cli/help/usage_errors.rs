use crate::support::xtop;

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
