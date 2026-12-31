use crate::cli::help;
use crate::core::layers;

/// Dispatch `xtop layer <command> ...`.
pub(crate) fn layer_command(args: &[String]) -> anyhow::Result<()> {
    match args.get(2).map(String::as_str) {
        None | Some("-h") | Some("--help") => {
            help::show(help::LAYER);
            Ok(())
        }
        Some("install") => super::install::install_command(args),
        Some("list") => super::info::list_command(args),
        Some("use") => super::select::use_command(args),
        Some("remove") => super::select::remove_command(args),
        Some("info") => super::info::info_command(args),
        Some("run") => super::run::run_command(args),
        Some("config") => super::config_cmd::config_command(args),
        Some(other) => help::usage_error(help::LAYER, &format!("unknown layer command '{other}'")),
    }
}

/// Dispatch `xtop <layer> ...` when `<layer>` is an installed layer.
pub(crate) fn maybe_layer_command(args: &[String]) -> Option<anyhow::Result<()>> {
    let name = args.get(1)?;
    if name.starts_with('-') || layers::is_system(name) {
        return None;
    }
    let layer = layers::find(name)?;
    Some(super::run::layer_cli(layer, &args[2..]))
}
