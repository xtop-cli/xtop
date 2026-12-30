use super::support::*;

#[test]
fn wireless_details_render_ssid_and_signal() {
    let mut state = TinyState::sampled_networks(&["wlan0"]);
    state
        .snap
        .details
        .networks
        .push(xtop_addon_api::model::NetworkDetails {
            name: "wlan0".into(),
            mac: "aa:bb:cc:dd:ee:ff".into(),
            wireless: Some(xtop_addon_api::model::WirelessInfo {
                ssid: Some("TestNet".into()),
                signal_dbm: Some(-55),
                link_quality: Some(80),
                frequency_mhz: Some(5200),
            }),
            ..Default::default()
        });
    let mut term = terminal(100, 10);
    draw(&mut term, &state, Rect::new(0, 0, 100, 10));
    let text = all_text(&term);
    assert!(text.contains("TestNet"), "wireless SSID: {text}");
    assert!(text.contains("-55dBm"), "wireless signal: {text}");
}
