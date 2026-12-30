use std::process::{Command, Output};

/// Build a command for the binary under test.
pub fn xtop() -> Command {
    Command::new(env!("CARGO_BIN_EXE_xtop"))
}

/// Run `xtop` with the given arguments and capture its output.
pub fn help(args: &[&str]) -> Output {
    xtop().args(args).output().expect("run xtop help")
}
