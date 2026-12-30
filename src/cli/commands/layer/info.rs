use crate::cli::help;
use crate::core::config;
use crate::core::layers;

/// `xtop layer list`.
pub(super) fn list_command(args: &[String]) -> anyhow::Result<()> {
    if help::wants_help(&args[3..]) {
        help::show(help::LAYER_LIST);
        return Ok(());
    }
    if args.len() > 3 {
        help::usage_error(help::LAYER_LIST, "Usage: xtop layer list");
    }
    let active = config::load_config().layer;
    for summary in layers::summaries() {
        let marker = if summary.name == active { "*" } else { " " };
        let status = if summary.builtin {
            "built-in"
        } else {
            "installed"
        };
        println!(
            "{marker} {:<12} {:<8} {:<6} {:<9} {}",
            summary.name,
            summary.version,
            summary.runtime.as_str(),
            status,
            summary.description
        );
    }
    Ok(())
}

/// `xtop layer info <name> [--json]`.
pub(super) fn info_command(args: &[String]) -> anyhow::Result<()> {
    if help::wants_help(&args[3..]) {
        help::show(help::LAYER_INFO);
        return Ok(());
    }
    let Some(name) = args.get(3) else {
        help::usage_error(help::LAYER_INFO, "Usage: xtop layer info <name> [--json]");
    };
    let json = match args.get(4).map(String::as_str) {
        None => false,
        Some("--json") => true,
        Some(other) => {
            help::usage_error(help::LAYER_INFO, &format!("unknown argument '{other}'"));
        }
    };
    if args.len() > 5 {
        help::usage_error(help::LAYER_INFO, "too many arguments");
    }
    if layers::is_system(name) {
        let manifest = layers::builtin_system_manifest();
        print_manifest(manifest, json, None);
        return Ok(());
    }
    let Some(layer) = layers::find(name) else {
        anyhow::bail!("layer '{name}' is not installed (try 'xtop layer list')");
    };
    let dir = layer.dir.display().to_string();
    print_manifest(layer.manifest, json, Some(&dir));
    Ok(())
}

fn print_manifest(manifest: xtop_layer_api::LayerManifest, json: bool, dir: Option<&str>) {
    if json {
        match serde_json::to_string_pretty(&manifest) {
            Ok(text) => println!("{text}"),
            Err(error) => eprintln!("failed to encode manifest: {error}"),
        }
        return;
    }
    println!("name: {}", manifest.name);
    println!("version: {}", manifest.version);
    println!("description: {}", manifest.description);
    println!("kind: {}", manifest.kind);
    println!("runtime: {}", manifest.runtime.as_str());
    println!(
        "entry: {}",
        manifest.entry.as_deref().unwrap_or("(built-in)")
    );
    println!("sdk_version: {}", manifest.sdk_version);
    println!("min_xtop_version: {}", manifest.min_xtop_version);
    if let Some(dir) = dir {
        println!("installed: {dir}");
    }
    println!("commands: {}", manifest.commands.len());
    println!("actions: {}", manifest.actions.len());
    println!("config_fields: {}", manifest.config.fields.len());
    if !manifest.provides.is_empty() {
        println!("provides: {}", manifest.provides.join(", "));
    }
    match &manifest.guest_runtime {
        Some(runtime) => println!("guest_runtime: {}", runtime.id),
        None => println!("guest_runtime: none"),
    }
}
