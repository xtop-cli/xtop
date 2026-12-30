use crate::cli::help;
use crate::core::layers;

/// `xtop layer run <name>`.
pub(super) fn run_command(args: &[String]) -> anyhow::Result<()> {
    if help::wants_help(&args[3..]) {
        help::show(help::LAYER_RUN);
        return Ok(());
    }
    let Some(name) = args.get(3) else {
        help::usage_error(help::LAYER_RUN, "Usage: xtop layer run <name>");
    };
    if args.len() > 4 {
        help::usage_error(help::LAYER_RUN, "too many arguments");
    }
    if layers::is_system(name) {
        return crate::cli::commands::tui::run_tui();
    }
    if layers::find(name).is_none() {
        anyhow::bail!("layer '{name}' is not installed (try 'xtop layer list')");
    }
    crate::cli::commands::tui::run_layer_tui(name)
}

/// Run `xtop <layer> [args...]`: help, TUI view or a layer command.
pub(crate) fn layer_cli(layer: layers::InstalledLayer, rest: &[String]) -> anyhow::Result<()> {
    if help::wants_help(rest) {
        match help::layer_help_for_args(&layer.manifest, rest) {
            Ok(text) => println!("{text}"),
            Err(error) => {
                eprintln!("{error}");
                eprintln!();
                println!("{}", help::layer_help(&layer.manifest));
                std::process::exit(2);
            }
        }
        return Ok(());
    }
    if rest.is_empty() {
        return crate::cli::commands::tui::run_layer_tui(&layer.manifest.name);
    }
    let (command, command_args) = if rest[0].starts_with('-') {
        (String::new(), rest.to_vec())
    } else {
        (rest[0].clone(), rest[1..].to_vec())
    };
    let mut session = layers::LayerSession::connect(&layer).map_err(anyhow::Error::msg)?;
    let config = layers::load_config(&layer);
    let result = session.command(&command, command_args, config);
    session.shutdown();
    let response = result.map_err(anyhow::Error::msg)?;
    if !response.stdout.is_empty() {
        print!("{}", response.stdout);
        if !response.stdout.ends_with('\n') {
            println!();
        }
    }
    if !response.stderr.is_empty() {
        eprint!("{}", response.stderr);
        if !response.stderr.ends_with('\n') {
            eprintln!();
        }
    }
    if response.exit_code != 0 {
        std::process::exit(response.exit_code);
    }
    Ok(())
}
