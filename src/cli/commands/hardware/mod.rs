//! `xtop hardware`: one-shot hardware inventory (BIOS, board, RAM, PCI/USB,
//! sensors, displays, storage, batteries and network devices).
//!
//! The inventory comes from `sinf::hardware::Hardware` (Linux/Windows full
//! backends; other platforms return empty/unsupported fields).

mod command;
mod devices;
mod format;
mod identity;
mod memory;
mod render;

pub(crate) use command::hardware_command;
