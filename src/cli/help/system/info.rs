//! Build information and installation diagnostics help text.

pub(crate) const INFO: &str = "\
xtop info - show build, path and tool information

Usage:
  xtop info [--json]

Prints the version, target, enabled features, configuration/asset/addon
paths, local asset-file counts and whether curl, git and cargo are
available.

Options:
  --json        Print a machine-readable JSON object
  -h, --help    Show this help and exit";

pub(crate) const DOCTOR: &str = "\
xtop doctor - diagnose the local installation

Usage:
  xtop doctor [--json]

Checks config-directory writability, config.json and assets.json parsing,
base theme/layout presence, the catalog URL and the external tools used by
downloads and addon installs. Exits with status 1 only when a check
fails; warnings do not fail.

Options:
  --json        Print a machine-readable JSON object
  -h, --help    Show this help and exit";
