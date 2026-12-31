//! Lightweight one-shot sampling for `xtop status <section>`.
//!
//! Each sampler touches only the sinf domains that section needs, so
//! memory/swap/load/uptime/disks/routes/dns/gpu/battery avoid the full
//! provider (and its 200 ms CPU warm-up).

mod cpu;
mod host;
mod load;
mod memory;
mod network;
mod storage;

pub(crate) use cpu::cpu;
pub(crate) use host::host;
pub(crate) use load::load_uptime;
pub(crate) use memory::memory;
pub(crate) use network::{network, routes_dns};
pub(crate) use storage::{battery, disk_io, disks, gpu};
