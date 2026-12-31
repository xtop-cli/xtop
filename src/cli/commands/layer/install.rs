use crate::cli::help;
use crate::core::layers::{install_layer, InstallLayerRequest};

/// `xtop layer install <name|path|url> [flags]`.
pub(super) fn install_command(args: &[String]) -> anyhow::Result<()> {
    if help::wants_help(&args[3..]) {
        help::show(help::LAYER_INSTALL);
        return Ok(());
    }
    let mut request = InstallLayerRequest::default();
    let mut positionals = Vec::new();
    let mut index = 3usize;
    while index < args.len() {
        let arg = args[index].as_str();
        match arg {
            "--force" => {
                request.force = true;
                index += 1;
            }
            "--repo" | "--sha256" | "--manifest" | "--binary" => {
                let Some(value) = args.get(index + 1) else {
                    help::usage_error(
                        help::LAYER_INSTALL,
                        &format!("option '{arg}' needs a value"),
                    );
                };
                match arg {
                    "--repo" => request.repo = Some(value.clone()),
                    "--sha256" => request.sha256 = Some(value.clone()),
                    "--manifest" => request.manifest = Some(value.clone()),
                    "--binary" => request.binary = Some(value.clone()),
                    _ => {}
                }
                index += 2;
            }
            other if other.starts_with('-') => {
                help::usage_error(help::LAYER_INSTALL, &format!("unknown option '{other}'"));
            }
            other => {
                positionals.push(other.to_string());
                index += 1;
            }
        }
    }
    if positionals.len() != 1 {
        help::usage_error(
            help::LAYER_INSTALL,
            "Usage: xtop layer install <name|path|url> [options]",
        );
    }
    request.target = positionals.remove(0);
    let report = install_layer(&request)?;
    let kind = if report.built { "built" } else { "installed" };
    println!(
        "Installed layer '{}' {} ({kind}) -> {}",
        report.name,
        report.version,
        report.dir.display()
    );
    Ok(())
}
