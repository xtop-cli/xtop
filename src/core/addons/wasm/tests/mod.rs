//! External-host tests: fake sessions for the adapter and a real shell host
//! for the line protocol. No wasmi or WAT is linked by the kernel tests.

mod fake_host;
mod fake_session;
mod fixtures;
mod manifest;
mod reload_failure;
mod reload_success;
mod render;
