//! `xtop addon` subcommand dispatch.

use crate::cli::help;

use super::{actions, catalog, catalog_flow, execute, inspect, path, remove};

pub(crate) fn addon_command(args: &[String]) -> anyhow::Result<()> {
    let Some(sub) = args.get(2) else {
        help::show(help::ADDON);
        return Ok(());
    };
    match sub.as_str() {
        "-h" | "--help" => {
            help::show(help::ADDON);
            Ok(())
        }
        "list" => catalog::list_command(args),
        "available" => catalog::available_command(args),
        "install" | "download" => {
            let help_text = if sub == "install" {
                help::ADDON_INSTALL
            } else {
                help::ADDON_DOWNLOAD
            };
            catalog_flow::catalog_install(sub, args, help_text)
        }
        "execute" | "run" => execute::execute_command(args),
        "inspect" => inspect::inspect_command(args),
        "actions" => actions::actions_command(args),
        "remove" => remove::remove_command(args),
        "path" => path::path_command(args),
        other => help::usage_error(
            help::ADDON,
            &format!("xtop addon: unknown command '{other}'"),
        ),
    }
}
