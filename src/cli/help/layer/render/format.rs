use xtop_layer_api::LayerCommand;

pub(super) fn format_command_line(parent: &str, command: &LayerCommand, indent: usize) -> String {
    let pad = " ".repeat(indent);
    let usage = if command.usage.trim().is_empty() {
        format!("xtop {parent} {}", command.name)
    } else {
        command.usage.trim().to_string()
    };
    let nested = if command.subcommands.is_empty() {
        String::new()
    } else {
        format!(" ({} subcommands)", command.subcommands.len())
    };
    format!(
        "{pad}  {:<14} {} [{}]{nested}\n",
        command.name, command.description, usage
    )
}
