//! Addon install and download help text.

pub(crate) const ADDON_INSTALL: &str = "\
xtop addon install - install catalog assets or runtime addons

Usage:
  xtop addon install <name>
  xtop addon install --all
  xtop addon install <name|--all> --force
  xtop addon install --source <path|git-url> [--force]
  xtop addon install --binary <url> [--sha256 <hex>] --manifest <path|url> [--force]

Catalog names install a theme or layout. --source installs a local path or
git repository; a process addon with a Cargo.toml triggers
'cargo build --release', while a wasm_v1 widget builds with
'--target wasm32-unknown-unknown' and copies the produced module. --binary
downloads a precompiled process_json_v1 or wasm_v1 entrypoint and requires
a manifest.

Options:
  --all         Install every theme and layout in the catalog
  --source      Local addon directory or git URL to build and install
  --binary      URL or local path of a precompiled addon entrypoint
  --sha256      Expected SHA-256 of the downloaded binary
  --manifest    Manifest path or URL for --binary
  --force       Replace existing files or addons
  -h, --help    Show this help and exit";

pub(crate) const ADDON_DOWNLOAD: &str = "\
xtop addon download - install themes or layouts from the catalog

Usage:
  xtop addon download <name>
  xtop addon download --all
  xtop addon download <name|--all> --force

This is an alias for catalog installs; use 'xtop addon install --source' or
'--binary' for runtime addons.

Options:
  --all         Install every theme and layout in the catalog
  --force       Replace existing files
  -h, --help    Show this help and exit";
