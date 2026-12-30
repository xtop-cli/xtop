//! `xtop hardware` argument handling.

use crate::cli::format::print_json;
use crate::cli::help;

use super::render::print_hardware;

pub(crate) fn hardware_command(args: &[String]) -> anyhow::Result<()> {
    if help::wants_help(&args[2..]) {
        help::show(help::HARDWARE);
        return Ok(());
    }
    let mut json = false;
    for arg in &args[2..] {
        match arg.as_str() {
            "--json" => json = true,
            other => help::usage_error(help::HARDWARE, &format!("unknown option '{other}'")),
        }
    }

    let hardware = sinf::hardware::Hardware::new()
        .map_err(|error| anyhow::anyhow!("hardware inventory failed: {error}"))?;
    if json {
        let value = serde_json::to_value(&hardware)
            .map_err(|error| anyhow::anyhow!("failed to encode hardware JSON: {error}"))?;
        return print_json(&value);
    }
    print_hardware(&hardware);
    Ok(())
}
