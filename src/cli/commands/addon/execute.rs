//! `xtop addon execute|run` subcommand.

use crate::cli::help;

pub(super) fn execute_command(args: &[String]) -> anyhow::Result<()> {
    if help::wants_help(&args[3..]) {
        help::show(help::ADDON_EXECUTE);
        return Ok(());
    }
    let Some(id) = args.get(3) else {
        help::usage_error(help::ADDON_EXECUTE, "provide an addon id");
    };
    let Some(action) = args.get(4) else {
        help::usage_error(help::ADDON_EXECUTE, "provide an action name");
    };
    let params = args.get(5).map(String::as_str).unwrap_or("");
    if args.len() > 6 {
        help::usage_error(help::ADDON_EXECUTE, "too many arguments");
    }
    cmd_execute(id, action, params)
}

fn cmd_execute(id: &str, action: &str, params: &str) -> anyhow::Result<()> {
    if let Some(result) = crate::core::addons::execute_extension(id, action, params) {
        let output = result.map_err(|error| {
            anyhow::anyhow!("extension '{id}' action '{action}' failed: {error}")
        })?;
        println!("{output}");
        return Ok(());
    }
    let cfg_dir = crate::core::config::config_dir();
    let mut state = crate::bootstrap::initialize_state(&cfg_dir)?;
    let output = state
        .with_plugin_manager_mut(|manager, host| manager.execute(host, id, action, params))
        .ok_or_else(|| anyhow::anyhow!("plugin manager not initialized"))?
        .map_err(|error| anyhow::anyhow!("addon '{id}' action '{action}' failed: {error}"))?;
    println!("{output}");
    Ok(())
}
