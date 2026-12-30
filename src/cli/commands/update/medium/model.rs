//! Update installation medium model.

#[derive(Clone, Debug)]
pub(crate) enum Medium {
    Xpm { package: String },
    Pacman { package: String },
    Cargo,
    Binary,
}

impl Medium {
    pub(crate) fn name(&self) -> &'static str {
        match self {
            Self::Xpm { .. } => "xpm",
            Self::Pacman { .. } => "pacman",
            Self::Cargo => "cargo",
            Self::Binary => "binary",
        }
    }

    pub(crate) fn package(&self) -> Option<&str> {
        match self {
            Self::Xpm { package } | Self::Pacman { package } => Some(package),
            Self::Cargo | Self::Binary => None,
        }
    }
}
