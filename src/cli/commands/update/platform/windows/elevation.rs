//! Elevated-shell requirement on Windows.

pub(super) const ELEVATION_HINT: &str =
    "xtop update needs elevated (Administrator) privileges to write to the install directory; \
     run xtop update from an elevated terminal";
