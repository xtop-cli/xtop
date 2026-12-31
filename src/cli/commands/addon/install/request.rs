//! Install request shape and flag detection.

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
