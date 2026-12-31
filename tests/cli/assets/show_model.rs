use crate::support::xtop;

#[test]
fn theme_and_layout_show_print_the_installed_model() {
    let theme = xtop()
        .args(["theme", "show", "x"])
        .output()
        .expect("run theme show");
    assert!(theme.status.success());
    let theme = String::from_utf8_lossy(&theme.stdout);
    assert!(theme.contains("name: x"));
    assert!(theme.contains("\"name\": \"x\""));

    let layout = xtop()
        .args(["layout", "show", "Base"])
        .output()
        .expect("run layout show");
    assert!(layout.status.success());
    let layout = String::from_utf8_lossy(&layout.stdout);
    assert!(layout.contains("name: Base"));
    assert!(layout.contains("\"name\": \"Base\""));
    assert!(layout.contains("\"widget\": \"base\""));
}
