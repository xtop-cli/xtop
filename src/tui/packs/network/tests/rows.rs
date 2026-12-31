use super::support::*;

#[test]
fn network_rows_single_line_when_wide_and_multiple() {
    let state = TinyState::sampled_networks(&["eth0", "wlan0", "lo"]);
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let body = body_lines(&term);
    for iface in ["eth0", "wlan0", "lo"] {
        assert!(
            body.iter().any(|l| l.contains(iface)),
            "iface {iface} listed"
        );
    }
    let text = body.join("\n");
    assert!(text.contains("RX"), "rates drawn: {text}");
    assert!(text.contains("TX"));
    assert!(text.contains("tot"), "wide rows show cumulative totals");
}

#[test]
fn network_iface_selection_restricts_rows() {
    let state = TinyState::sampled_networks(&["eth0", "wlan0", "lo"])
        .with_options(json!({ "ifaces": ["eth0", "wlan0"] }));
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let text = all_text(&term);
    assert!(text.contains("eth0"));
    assert!(text.contains("wlan0"));
    assert!(!text.contains("lo"), "unselected iface hidden");
}

#[test]
fn network_single_selection_shows_its_row_only() {
    let state =
        TinyState::sampled_networks(&["eth0", "wlan0"]).with_options(json!({ "ifaces": ["eth0"] }));
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let text = all_text(&term);
    assert!(text.contains("eth0"), "selected iface listed");
    assert!(!text.contains("wlan0"), "unselected iface hidden");
}

#[test]
fn network_narrow_box_uses_single_line_rows() {
    let state = TinyState::sampled_networks(&["eth0", "wlan0", "lo"]);
    for (w, h) in [(40, 15), (20, 10)] {
        let mut term = terminal(w, h);
        draw(&mut term, &state, Rect::new(0, 0, w, h));
        let body = body_lines(&term).join("\n");
        assert!(body.contains("RX"), "rows at {w}x{h}: {body}");
        assert!(body.contains("TX"));
        for l in body_lines(&term) {
            assert!(l.chars().count() <= w as usize - 2, "row fits inside: {l}");
        }
    }
}

#[test]
fn network_unknown_iface_names_fall_back_to_all() {
    let state = TinyState::sampled_networks(&["eth0", "wlan0"])
        .with_options(json!({ "ifaces": ["nope0"] }));
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let text = all_text(&term);
    assert!(text.contains("eth0") || text.contains("wlan0"));
}
