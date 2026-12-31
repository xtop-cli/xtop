use crate::support::xtop;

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
