//! `xtop update`: update the running installation through the medium that
//! installed it (xpm, pacman, cargo or a standalone release binary).

mod check;
mod command;
mod dry_run;
mod execute;
mod medium;
mod options;
mod plan;
mod platform;
#[cfg(test)]
mod tests;
mod version;

pub(crate) use command::update_command;
