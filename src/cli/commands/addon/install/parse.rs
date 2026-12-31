//! Option parsing for addon install commands.

use crate::cli::help;

use super::request::AddonInstall;

/// Parse the install options. `allow_positional` enables the typed-command
/// shortcut where the first bare argument is the source.
pub(crate) fn parse(args: &[String], help_text: &str, allow_positional: bool) -> AddonInstall {
    let mut source = None;
    let mut positional = None;
    let mut binary = None;
    let mut sha256 = None;
    let mut manifest = None;
    let mut force = false;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--force" => force = true,
            "--source" => source = Some(value(&mut iter, help_text, "--source").to_string()),
            "--binary" => binary = Some(value(&mut iter, help_text, "--binary").to_string()),
            "--sha256" => sha256 = Some(value(&mut iter, help_text, "--sha256").to_string()),
            "--manifest" => manifest = Some(value(&mut iter, help_text, "--manifest").to_string()),
            other if other.starts_with('-') => {
                help::usage_error(help_text, &format!("unknown option '{other}'"))
            }
            other if allow_positional && positional.is_none() => {
                positional = Some(other.to_string());
            }
            other if allow_positional => {
                help::usage_error(help_text, &format!("unexpected argument '{other}'"));
            }
            other => help::usage_error(help_text, &format!("unknown option '{other}'")),
        }
    }
    if let Some(positional) = positional {
        match source {
            Some(_) => help::usage_error(
                help_text,
                "provide either a positional source or --source, not both",
            ),
            None => source = Some(positional),
        }
    }
    match (source, binary) {
        (Some(source), None) => {
            if sha256.is_some() || manifest.is_some() {
                help::usage_error(help_text, "--sha256 and --manifest require --binary");
            }
            AddonInstall::Source { source, force }
        }
        (None, Some(url)) => {
            let Some(manifest) = manifest else {
                help::usage_error(help_text, "--manifest is required with --binary");
            };
            AddonInstall::Binary {
                url,
                sha256,
                manifest,
                force,
            }
        }
        (Some(_), Some(_)) => help::usage_error(help_text, "choose either --source or --binary"),
        (None, None) => help::usage_error(help_text, "provide a path or URL, --source or --binary"),
    }
}

fn value<'a>(iter: &mut std::slice::Iter<'a, String>, help_text: &str, flag: &str) -> &'a str {
    iter.next()
        .map(String::as_str)
        .unwrap_or_else(|| help::usage_error(help_text, &format!("{flag} needs a value")))
}
