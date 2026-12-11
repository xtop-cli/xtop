//! Network interfaces, routes and DNS output.

use crate::cli::format::format_bytes;
use crate::core::plugin_contract::model::SystemSnapshot;

pub(super) fn print_networks(snapshot: &SystemSnapshot) {
    if snapshot.networks.is_empty() {
        return;
    }
    println!("network:");
    for net in &snapshot.networks {
        let details = snapshot
            .details
            .networks
            .iter()
            .find(|details| details.name == net.name);
        let wireless = details
            .and_then(|details| details.wireless.as_ref())
            .map(|wireless| {
                let ssid = wireless.ssid.as_deref().unwrap_or("?");
                let signal = wireless
                    .signal_dbm
                    .map(|signal| format!(" {signal} dBm"))
                    .unwrap_or_default();
                format!("  wifi {ssid}{signal}")
            })
            .unwrap_or_default();
        let ip = if net.ip.is_empty() {
            String::new()
        } else {
            format!("  {}", net.ip.join(","))
        };
        println!(
            "  {:<16} rx {}/s  tx {}/s{}{}",
            net.name,
            format_bytes(net.rx_speed as u64),
            format_bytes(net.tx_speed as u64),
            ip,
            wireless
        );
    }
}

pub(super) fn print_routes(snapshot: &SystemSnapshot) {
    println!("routes:");
    for route in &snapshot.details.routes {
        let prefix = route
            .prefix_length
            .map(|prefix| format!("/{prefix}"))
            .unwrap_or_default();
        let metric = route
            .metric
            .map(|metric| format!(" metric {metric}"))
            .unwrap_or_default();
        println!(
            "  {}{} via {} dev {}{}",
            route.destination, prefix, route.gateway, route.interface, metric
        );
    }
}

pub(super) fn print_dns(snapshot: &SystemSnapshot) {
    println!("dns: {}", snapshot.details.dns_servers.join(", "));
}
