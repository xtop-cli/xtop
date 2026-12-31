//! Windows installer metadata.

use super::super::Installer;

const INSTALLER_URL: &str =
    "https://raw.githubusercontent.com/xtop-cli/xtop/main/install-prebuilt.ps1";

pub(crate) fn installer() -> Installer {
    Installer {
        url: INSTALLER_URL,
        program: "powershell",
        version_flag: "-Version",
    }
}
