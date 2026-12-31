use crate::support::xtop;

#[test]
fn tui_requires_a_terminal_without_emitting_screen_sequences() {
    let out = xtop().output().expect("run xtop without a terminal");
    assert!(!out.status.success());
    assert!(
        out.stdout.is_empty(),
        "non-TTY startup must not emit alternate-screen/mouse sequences"
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("requires a terminal"),
        "status={:?} stdout={:?} stderr={:?}",
        out.status,
        String::from_utf8_lossy(&out.stdout),
        stderr
    );
}
