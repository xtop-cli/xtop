//! Names, descriptions and JSON keys for status sections.

use super::model::StatusSection;

impl StatusSection {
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
