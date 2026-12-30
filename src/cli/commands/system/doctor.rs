//! `xtop doctor` command.

use crate::cli::help;
use crate::core::assets;
use crate::core::config;
use serde_json::json;

use super::check::{Check, Status};
use super::checks::{
    check_base_asset, check_config_parse, check_dir_writable, check_manifest, check_tool,
};

pub(crate) fn doctor_command(args: &[String]) -> anyhow::Result<()> {
    if help::wants_help(&args[2..]) {
        help::show(help::DOCTOR);
        return Ok(());
    }
    let mut json_output = false;
    for arg in &args[2..] {
        match arg.as_str() {
            "--json" => json_output = true,
            other => help::usage_error(help::DOCTOR, &format!("unknown option '{other}'")),
        }
    }

    let checks: Vec<Check> = vec![
        check_dir_writable("config directory", &config::config_dir()),
        check_config_parse(),
        check_base_asset(
            "base theme (themes/x.jsonc)",
            &assets::themes_dir().join("x.jsonc"),
        ),
        check_base_asset(
            "base layout (layouts/base.jsonc)",
            &assets::layouts_dir().join(format!("{}.jsonc", assets::BASE_LAYOUT_STEM)),
        ),
        check_manifest(),
        check_tool("curl (asset downloads)", "curl"),
        check_tool("git (addon installs)", "git"),
        check_tool("cargo (addon installs)", "cargo"),
        Check::ok("catalog URL", assets::catalog_url()),
    ];

    let failed = checks.iter().any(|check| check.status == Status::Fail);
    if json_output {
        let value = json!({
            "schema": 1,
            "ok": !failed,
            "checks": checks.iter().map(Check::value).collect::<Vec<_>>(),
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&value)
                .map_err(|error| anyhow::anyhow!("failed to encode JSON: {error}"))?
        );
    } else {
        for check in &checks {
            println!(
                "[{}] {}: {}",
                check.status.label(),
                check.name,
                check.detail
            );
        }
    }
    if failed {
        anyhow::bail!("doctor found one or more failed checks");
    }
    Ok(())
}
