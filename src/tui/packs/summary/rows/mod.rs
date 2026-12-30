//! The five summary content rows.

mod cpu;
mod gauge;
mod gauge_tail;
mod load;
mod procs;
mod uptime;

pub(crate) use cpu::cpu_avg;
pub(crate) use gauge::gauge_row;
pub(crate) use load::load_row;
pub(crate) use procs::procs_row;
pub(crate) use uptime::uptime_row;
