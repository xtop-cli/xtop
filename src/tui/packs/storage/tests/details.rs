use super::support::*;

#[test]
fn extended_disk_details_render_kind_and_inodes() {
    let mut state = TinyState::sampled_disks(&["/"]);
    state
        .snap
        .details
        .disks
        .push(xtop_addon_api::model::DiskDetails {
            mount_point: "/".into(),
            kind: "SSD".into(),
            inodes_percent: Some(42.0),
            ..Default::default()
        });
    let mut term = terminal(100, 10);
    draw(&mut term, &state, Rect::new(0, 0, 100, 10));
    let text = all_text(&term);
    assert!(text.contains("SSD"), "disk kind: {text}");
    assert!(text.contains("ino 42%"), "inode usage: {text}");
}

#[test]
fn storage_disk_selection_restricts_rows() {
    let state = TinyState::sampled_disks(&["/", "/home", "/boot"])
        .with_options(json!({ "disks": ["/", "/boot"] }));
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let text = all_text(&term);
    assert!(text.contains("/boot"), "boot row drawn: {text}");
    assert!(!text.contains("/home"), "unselected mount hidden");
}

#[test]
fn storage_unknown_mounts_fall_back_to_all() {
    let state =
        TinyState::sampled_disks(&["/", "/home"]).with_options(json!({ "disks": ["/missing"] }));
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    assert!(all_text(&term).contains("/home"));
}
