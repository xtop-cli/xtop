//! Windows battery probe via `GetSystemPowerStatus`.
//!
//! Windows reports one aggregate battery through this API (a single
//! `BatteryInfo` when present; desktops legitimately return an empty list).

mod probe;
mod status;

#[cfg(test)]
mod tests;

pub use probe::read_batteries;
