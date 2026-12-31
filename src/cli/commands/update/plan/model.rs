//! Update plan model.

use super::super::platform::Installer;

pub(crate) struct Plan {
    pub(crate) program: Option<String>,
    pub(crate) args: Vec<String>,
    pub(crate) display: String,
    pub(crate) installer: Option<Installer>,
    pub(crate) needs_privilege: bool,
}
