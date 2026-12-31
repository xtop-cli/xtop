#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FullScreenWidget {
    #[default]
    None,
    Cpu,
    Memory,
    Storage,
    Network,
    Processes,
    DiskIO,
    Gpu,
    Battery,
}

impl FullScreenWidget {
    pub fn next(self) -> Self {
        match self {
            Self::None => Self::Cpu,
            Self::Cpu => Self::Memory,
            Self::Memory => Self::Storage,
            Self::Storage => Self::Network,
            Self::Network => Self::Processes,
            Self::Processes => Self::DiskIO,
            Self::DiskIO => Self::Gpu,
            Self::Gpu => Self::Battery,
            Self::Battery => Self::None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "",
            Self::Cpu => "CPU",
            Self::Memory => "Memory",
            Self::Storage => "Storage",
            Self::Network => "Network",
            Self::Processes => "Processes",
            Self::DiskIO => "Disk I/O",
            Self::Gpu => "GPU",
            Self::Battery => "Battery",
        }
    }
}
