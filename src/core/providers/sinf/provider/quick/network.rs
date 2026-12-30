use std::collections::HashMap;
use std::time::{Duration, Instant};

use sinf::network::Networks;
use xtop_addon_api::model::{SystemDetails, SystemInfo, SystemSnapshot};

use super::super::details::{collect_dns_servers, collect_network_details, collect_routes};
use super::super::snapshot::networks::map_networks;

const WARMUP_MS: u64 = 230;

pub(crate) fn routes_dns() -> Result<(SystemSnapshot, SystemInfo), String> {
    let networks = Networks::new_with_refreshed_list().map_err(|error| error.to_string())?;
    let snapshot = SystemSnapshot {
        details: SystemDetails {
            routes: collect_routes(&networks),
            dns_servers: collect_dns_servers(&networks),
            ..Default::default()
        },
        ..Default::default()
    };
    Ok((snapshot, SystemInfo::default()))
}

pub(crate) fn network() -> Result<(SystemSnapshot, SystemInfo), String> {
    let started = Instant::now();
    let mut networks = Networks::new_with_refreshed_list().map_err(|error| error.to_string())?;
    let settle = Duration::from_millis(WARMUP_MS).saturating_sub(started.elapsed());
    if !settle.is_zero() {
        std::thread::sleep(settle);
    }
    networks.refresh(true);
    let elapsed = started.elapsed().as_secs_f64().max(0.001);
    let mut rx = HashMap::new();
    let mut tx = HashMap::new();
    for (name, data) in networks.iter() {
        let name = name.to_string_lossy().to_string();
        rx.insert(name.clone(), data.received() as f64 / elapsed);
        tx.insert(name, data.transmitted() as f64 / elapsed);
    }
    let snapshot = SystemSnapshot {
        networks: map_networks(&networks, &rx, &tx),
        details: SystemDetails {
            networks: collect_network_details(&networks),
            ..Default::default()
        },
        ..Default::default()
    };
    Ok((snapshot, SystemInfo::default()))
}
