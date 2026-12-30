use super::support::*;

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
