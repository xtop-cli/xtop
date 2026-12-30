//! Interface rates, totals and wireless tail text.

use crate::core::pack::WidgetState;
use crate::tui::packs::shared::util::{format_bytes_short, format_rate};
use xtop_addon_api::model::NetworkInfo;

use super::wireless::wireless_text;

pub(super) struct IfaceTexts {
    pub rx_text: String,
    pub tx_text: String,
    pub body: String,
    pub tail: String,
}

/// Format rates, cumulative totals and wireless details for one interface.
pub(super) fn iface_text(state: &dyn WidgetState, net: &NetworkInfo, width: u16) -> IfaceTexts {
    let rx_text = format_rate(net.rx_speed);
    let tx_text = format_rate(net.tx_speed);
    let tot = if width >= crate::tui::packs::network::render::TOT_MIN_WIDTH {
        format!(
            "tot {} / {}",
            format_bytes_short(net.received),
            format_bytes_short(net.transmitted)
        )
    } else {
        String::new()
    };
    let body = format!("RX {rx_text}  TX {tx_text}");
    // Extended sinf wireless data: SSID and signal when the interface is
    // wireless. Only drawn when it fully fits after the rates/totals.
    let wireless = wireless_text(state, &net.name);
    let mut tail = String::new();
    if !tot.is_empty() {
        tail.push_str("  ");
        tail.push_str(&tot);
    }
    if !wireless.is_empty() {
        tail.push_str("  ");
        tail.push_str(&wireless);
    }
    IfaceTexts {
        rx_text,
        tx_text,
        body,
        tail,
    }
}
