//! Shared parsing and execution for `xtop addon install` and the typed
//! `xtop <kind> install` groups.
//!
//! Both forms accept the same `--source` / `--binary` options. The typed
//! groups also accept a bare path or URL as a shortcut for `--source`, and
//! pass the expected [`AddonKind`] through so a mismatched manifest fails
//! before anything is built, downloaded or staged.

use crate::cli::help;
use crate::core::addons;
use crate::core::addons::contract::AddonKind;

pub(crate) enum AddonInstall {
    Source {
        source: String,
        force: bool,
    },
    Binary {
        url: String,
        sha256: Option<String>,
        manifest: String,
        force: bool,
    },
}

/// Whether `xtop addon install` should install a runtime addon instead of a
/// catalog theme/layout. Only explicit flags count, so catalog names keep
/// their existing meaning.
pub(crate) fn wants_flag_install(args: &[String]) -> bool {
    args.iter().any(|arg| {
        matches!(
            arg.as_str(),
            "--source" | "--binary" | "--sha256" | "--manifest"
        )
    })
}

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

/// Install one parsed request, optionally requiring a manifest kind.
pub(crate) fn run(request: AddonInstall, expected_kind: Option<AddonKind>) -> anyhow::Result<()> {
    let report = match request {
        AddonInstall::Source { source, force } => {
            addons::install_source(&source, force, expected_kind)?
        }
        AddonInstall::Binary {
            url,
            sha256,
            manifest,
            force,
        } => addons::install_binary(
            &url,
            sha256.as_deref(),
            Some(&manifest),
            force,
            expected_kind,
        )?,
    };
    println!(
        "Installed {} addon '{}' ({}) into {}",
        report.kind.dir_name(),
        report.id,
        report.name,
        report.dir.display()
    );
    Ok(())
}

/// `xtop addon install` runtime-addon branch.
pub(crate) fn cmd_addon(args: &[String], help_text: &str) -> anyhow::Result<()> {
    run(parse(args, help_text, false), None)
}
