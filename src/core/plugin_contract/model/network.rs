//! Network interface, route and wireless data.

#[derive(Debug, Clone)]
pub struct NetworkInfo {
    pub name: String,
    pub received: u64,
    pub transmitted: u64,
    pub rx_speed: f64,
    pub tx_speed: f64,
    pub ip: Vec<String>,
}

/// One system route.
#[derive(Debug, Clone, Default)]
pub struct RouteInfo {
    pub destination: String,
    pub gateway: String,
    pub interface: String,
    pub metric: Option<u32>,
    pub prefix_length: Option<u8>,
    pub flags: u32,
}

/// Extended details for one network interface.
#[derive(Debug, Clone, Default)]
pub struct NetworkDetails {
    pub name: String,
    pub mac: String,
    pub wireless: Option<WirelessInfo>,
}

/// Wireless interface data (SSID, signal, quality, frequency).
#[derive(Debug, Clone, Default)]
pub struct WirelessInfo {
    pub ssid: Option<String>,
    pub signal_dbm: Option<i32>,
    pub link_quality: Option<u8>,
    pub frequency_mhz: Option<u32>,
}
