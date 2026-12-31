//! `StatusSection` variants, list and parser.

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
}
