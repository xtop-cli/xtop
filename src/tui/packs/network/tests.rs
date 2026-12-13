use crate::core::render::WidgetState;
use crate::tui::packs::network::render;
use crate::tui::packs::testkit::*;
use ratatui::backend::TestBackend;
use ratatui::layout::Rect;
use ratatui::Terminal;
use serde_json::json;
use std::collections::VecDeque;
fn draw(term: &mut Terminal<TestBackend>, state: &dyn WidgetState, area: Rect) {
    term.draw(|frame| render(frame, state, area))
        .unwrap_or_else(|e| panic!("`network` failed to render: {e}"));
}

#[test]
fn wireless_details_render_ssid_and_signal() {
    let mut state = TinyState::sampled_networks(&["wlan0"]);
    state
        .snap
        .details
        .networks
        .push(crate::core::plugin_contract::model::NetworkDetails {
            name: "wlan0".into(),
            mac: "aa:bb:cc:dd:ee:ff".into(),
            wireless: Some(crate::core::plugin_contract::model::WirelessInfo {
                ssid: Some("TestNet".into()),
                signal_dbm: Some(-55),
                link_quality: Some(80),
                frequency_mhz: Some(5200),
            }),
        });
    let mut term = terminal(100, 10);
    draw(&mut term, &state, Rect::new(0, 0, 100, 10));
    let text = all_text(&term);
    assert!(text.contains("TestNet"), "wireless SSID: {text}");
    assert!(text.contains("-55dBm"), "wireless signal: {text}");
}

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

#[test]
fn network_history_chart_is_dual_series_colored() {
    // RX dominates on the right, TX on the left: both role colors must
    // appear (the per-cell color follows the higher series).
    let mut state = TinyState::sampled_networks(&["eth0"]);
    let mut rx = VecDeque::new();
    let mut tx = VecDeque::new();
    for (i, r, t) in [
        (0.0, 0.0, 60.0),
        (1.0, 10.0, 55.0),
        (2.0, 20.0, 50.0),
        (3.0, 70.0, 40.0),
        (4.0, 90.0, 20.0),
    ] {
        rx.push_back((i, r));
        tx.push_back((i, t));
    }
    state.net_rx_history = rx;
    state.net_tx_history = tx;
    let mut term = terminal(80, 24);
    draw(&mut term, &state, Rect::new(0, 0, 80, 24));
    let text = all_text(&term);
    assert!(text.contains('⣿'), "net chart braille present: {text}");
    let buf = term.backend().buffer();
    let mut rx_cells = 0;
    let mut tx_cells = 0;
    for cell in buf.content() {
        let s = cell.symbol();
        if matches!(s, "⣀" | "⣰" | "⣶" | "⣿") {
            if color_eq(cell.style().fg.unwrap_or_default(), [64, 64, 64]) {
                rx_cells += 1;
            }
            if color_eq(cell.style().fg.unwrap_or_default(), [80, 80, 80]) {
                tx_cells += 1;
            }
        }
    }
    assert!(rx_cells > 0, "RX role paints cells");
    assert!(tx_cells > 0, "TX role paints cells");
}

// -----------------------------------------------------------------------
// Storage + disk_io widgets (UX7.2)
// -----------------------------------------------------------------------

#[test]
fn ux8_network_rows_expand_when_the_chart_cannot_run() {
    // Chart histories empty: the iface rows may use the whole box.
    let state = TinyState::sampled_networks(&["eth0", "wlan0", "lo", "docker0"]);
    let mut term = terminal(80, 10);
    draw(&mut term, &state, Rect::new(0, 0, 80, 10));
    let body = body_lines(&term);
    for iface in ["eth0", "wlan0", "lo", "docker0"] {
        assert!(body.iter().any(|l| l.contains(iface)), "{iface} listed");
    }
    // And when the chart is ready it consumes the leftover rows.
    let ready = TinyState::sampled_networks(&["eth0"]).with_options(json!({}));
    let mut term2 = terminal(80, 20);
    let mut state2 = ready;
    let mut rx = VecDeque::new();
    let mut tx = VecDeque::new();
    for t in 0..30 {
        rx.push_back((t as f64, 10.0 + t as f64 * 2.0));
        tx.push_back((t as f64, 5.0 + t as f64));
    }
    state2.net_rx_history = rx;
    state2.net_tx_history = tx;
    draw(&mut term2, &state2, Rect::new(0, 0, 80, 20));
    assert!(
        all_text(&term2).contains('⣿'),
        "net chart braille in the leftover rows"
    );
}
