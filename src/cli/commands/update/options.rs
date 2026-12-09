//! Argument parsing for `xtop update`.

use crate::cli::help;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MethodChoice {
    Auto,
    Xpm,
    Pacman,
    Cargo,
    Binary,
}

pub(super) struct Options {
    pub(super) check: bool,
    pub(super) dry_run: bool,
    pub(super) yes: bool,
    pub(super) force: bool,
    pub(super) all_features: bool,
    pub(super) json: bool,
    pub(super) version: Option<String>,
    pub(super) method: MethodChoice,
}

pub(super) fn parse_options(args: &[String]) -> anyhow::Result<Options> {
    let mut options = Options {
        check: false,
        dry_run: false,
        yes: false,
        force: false,
        all_features: false,
        json: false,
        version: None,
        method: MethodChoice::Auto,
    };
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--check" => options.check = true,
            "--dry-run" => options.dry_run = true,
            "--yes" | "-y" => options.yes = true,
            "--force" => options.force = true,
            "--all-features" => options.all_features = true,
            "--json" => options.json = true,
            "--method" => {
                index += 1;
                let Some(value) = args.get(index) else {
                    help::usage_error(
                        help::UPDATE,
                        "--method needs auto, xpm, pacman, cargo or binary",
                    );
                };
                options.method = match value.as_str() {
                    "auto" => MethodChoice::Auto,
                    "xpm" => MethodChoice::Xpm,
                    "pacman" => MethodChoice::Pacman,
                    "cargo" => MethodChoice::Cargo,
                    "binary" | "bin" => MethodChoice::Binary,
                    other => help::usage_error(
                        help::UPDATE,
                        &format!(
                            "unknown method '{other}': use auto, xpm, pacman, cargo or binary"
                        ),
                    ),
                };
            }
            "--version" => {
                index += 1;
                let Some(value) = args.get(index) else {
                    help::usage_error(help::UPDATE, "--version needs a release version");
                };
                options.version = Some(value.trim_start_matches('v').to_string());
            }
            other => help::usage_error(help::UPDATE, &format!("unknown option '{other}'")),
        }
        index += 1;
    }
    Ok(options)
}
