//! The focused `xtop status` section enum and its JSON projection.

use serde_json::Value;

/// One section of the `xtop status` snapshot. `Summary` keeps the full
/// historical output; every other variant is a focused quick query.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum StatusSection {
    Summary,
    Host,
    Cpu,
    Memory,
    Swap,
    Load,
    Uptime,
    Disks,
    DiskIo,
    Network,
    Battery,
    Gpu,
    Routes,
    Dns,
}

impl StatusSection {
    pub(crate) const ALL: [Self; 14] = [
        Self::Summary,
        Self::Host,
        Self::Cpu,
        Self::Memory,
        Self::Swap,
        Self::Load,
        Self::Uptime,
        Self::Disks,
        Self::DiskIo,
        Self::Network,
        Self::Battery,
        Self::Gpu,
        Self::Routes,
        Self::Dns,
    ];

    pub(crate) fn parse(raw: &str) -> Option<Self> {
        match raw.to_ascii_lowercase().as_str() {
            "summary" | "all" => Some(Self::Summary),
            "host" => Some(Self::Host),
            "cpu" => Some(Self::Cpu),
            "memory" | "mem" | "ram" => Some(Self::Memory),
            "swap" => Some(Self::Swap),
            "load" => Some(Self::Load),
            "uptime" => Some(Self::Uptime),
            "disks" | "disk" => Some(Self::Disks),
            "disk-io" | "disk_io" | "io" => Some(Self::DiskIo),
            "network" | "net" => Some(Self::Network),
            "battery" | "batteries" => Some(Self::Battery),
            "gpu" | "gpus" => Some(Self::Gpu),
            "routes" | "route" => Some(Self::Routes),
            "dns" => Some(Self::Dns),
            _ => None,
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Summary => "summary",
            Self::Host => "host",
            Self::Cpu => "cpu",
            Self::Memory => "memory",
            Self::Swap => "swap",
            Self::Load => "load",
            Self::Uptime => "uptime",
            Self::Disks => "disks",
            Self::DiskIo => "disk-io",
            Self::Network => "network",
            Self::Battery => "battery",
            Self::Gpu => "gpu",
            Self::Routes => "routes",
            Self::Dns => "dns",
        }
    }

    pub(crate) fn description(self) -> &'static str {
        match self {
            Self::Summary => "Complete snapshot (default).",
            Self::Host => "Hostname, OS, kernel, desktop, shell and CPU model.",
            Self::Cpu => "Aggregate CPU usage and temperature, plus per-core details.",
            Self::Memory => "RAM total, used, available, free and used percentage.",
            Self::Swap => "Swap total, used, free and used percentage.",
            Self::Load => "One, five and fifteen minute load averages.",
            Self::Uptime => "System uptime.",
            Self::Disks => "Mount points, filesystems, used and available space.",
            Self::DiskIo => "Per-device read/write totals and current rates.",
            Self::Network => "Interfaces with current RX/TX rates.",
            Self::Battery => "Batteries with charge percentage and state.",
            Self::Gpu => "GPUs with usage, temperature and memory.",
            Self::Routes => "System routes (IPv4/IPv6).",
            Self::Dns => "Configured DNS servers.",
        }
    }

    pub(crate) fn json_key(self) -> Option<&'static str> {
        match self {
            Self::Summary => None,
            Self::Host => Some("host"),
            Self::Cpu => Some("cpu"),
            Self::Memory => Some("memory"),
            Self::Swap => Some("swap"),
            Self::Load => Some("load"),
            Self::Uptime => Some("uptime_seconds"),
            Self::Disks => Some("disks"),
            Self::DiskIo => Some("disk_io"),
            Self::Network => Some("networks"),
            Self::Battery => Some("batteries"),
            Self::Gpu => Some("gpus"),
            Self::Routes => Some("routes"),
            Self::Dns => Some("dns_servers"),
        }
    }

    pub(crate) fn names() -> String {
        Self::ALL
            .iter()
            .map(|section| section.name())
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// Keep the schema/kind envelope and only the requested section's JSON key.
pub(crate) fn status_section_value(value: &Value, section: StatusSection) -> Value {
    let Some(key) = section.json_key() else {
        return value.clone();
    };
    let mut object = serde_json::Map::new();
    for key in ["schema", "kind"] {
        if let Some(value) = value.get(key) {
            object.insert(key.to_string(), value.clone());
        }
    }
    if let Some(value) = value.get(key) {
        object.insert(key.to_string(), value.clone());
    }
    Value::Object(object)
}
