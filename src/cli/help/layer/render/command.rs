use xtop_layer_api::{LayerCommand, LayerManifest};

use super::format::format_command_line;

/// Help for one command path (`xtop <layer> <cmd> [subcmd] --help`).
pub(super) fn layer_command_help(
    manifest: &LayerManifest,
    path: &[String],
) -> Result<String, String> {
    let name = &manifest.name;
    let command = find_command(manifest, path)
        .ok_or_else(|| format!("unknown command '{}'", path.join(" ")))?;
    let full = format!("{name} {}", path.join(" "));
    let mut out = String::new();
    out.push_str(&format!("xtop {full} - {}\n\n", command.description));
    if command.usage.trim().is_empty() {
        out.push_str(&format!("Usage:\n  xtop {full} [options]\n\n"));
    } else {
        out.push_str(&format!("Usage:\n  {}\n\n", command.usage.trim()));
    }
    if !command.flags.is_empty() {
        out.push_str("Flags:\n");
        for flag in &command.flags {
            let short = flag
                .short
                .as_ref()
                .map(|letter| format!("-{letter}, "))
                .unwrap_or_else(|| "    ".to_string());
            let value = if flag.takes_value {
                format!(" <{}>", flag.value_name.as_deref().unwrap_or("value"))
            } else {
                String::new()
            };
            out.push_str(&format!(
                "  {short}--{}{value:<18} {}\n",
                flag.name, flag.description
            ));
        }
        out.push('\n');
    }
    if !command.subcommands.is_empty() {
        out.push_str("Subcommands:\n");
        for sub in &command.subcommands {
            out.push_str(&format_command_line(&full, sub, 0));
        }
        out.push('\n');
    }
    out.push_str("Options:\n  -h, --help    Show this help and exit");
    Ok(out)
}

pub(super) fn find_command<'a>(
    manifest: &'a LayerManifest,
    path: &[String],
) -> Option<&'a LayerCommand> {
    let mut current: Option<&LayerCommand> = None;
    let mut commands = &manifest.commands;
    for word in path {
        let found = commands.iter().find(|command| &command.name == word)?;
        current = Some(found);
        commands = &found.subcommands;
    }
    current
}
