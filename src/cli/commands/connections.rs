//! `xtop connections`: open TCP/UDP/Unix sockets from sinf.

use crate::cli::format::print_json;
use crate::cli::help;
use crate::core::providers::sinf::SinfProvider;

pub(crate) fn connections_command(args: &[String]) -> anyhow::Result<()> {
    if help::wants_help(&args[2..]) {
        help::show(help::CONNECTIONS);
        return Ok(());
    }
    let mut json = false;
    for arg in &args[2..] {
        match arg.as_str() {
            "--json" => json = true,
            other => help::usage_error(help::CONNECTIONS, &format!("unknown option '{other}'")),
        }
    }

    let provider = SinfProvider::try_new()
        .map_err(|error| anyhow::anyhow!("failed to initialize sinf: {error}"))?;
    let connections = provider.connections();
    if json {
        let value = serde_json::to_value(&connections)
            .map_err(|error| anyhow::anyhow!("failed to encode connections JSON: {error}"))?;
        return print_json(&value);
    }
    println!(
        "{:<6} {:<28} {:<28} {:<14} UID",
        "PROTO", "LOCAL", "REMOTE", "STATE"
    );
    for connection in &connections {
        println!(
            "{:<6} {:<28} {:<28} {:<14} {}",
            connection.protocol,
            truncate(&connection.local_address, 28),
            truncate(&connection.remote_address, 28),
            connection.state,
            connection
                .uid
                .map(|uid| uid.to_string())
                .unwrap_or_else(|| "-".to_string())
        );
    }
    Ok(())
}

fn truncate(value: &str, max: usize) -> String {
    if value.chars().count() <= max {
        value.to_string()
    } else {
        let mut out: String = value.chars().take(max.saturating_sub(1)).collect();
        out.push('~');
        out
    }
}
