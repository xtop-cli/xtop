//! Help text for the typed runtime-addon groups (`plugin`, `effect`,
//! `widget`, `extension`). The text is generated from the kind name so the
//! four groups cannot drift apart.

pub(crate) fn kind_group(kind: &str) -> String {
    format!(
        "\
xtop {kind} - install and manage runtime {kind} addons

Usage:
  xtop {kind} <command> [arguments]

Commands:
  install <path|git-url> [--force]
                          Build and install a {kind} addon
  install --source <path|git-url> [--force]
                          Same as the positional form
  install --binary <url> --manifest <path|url> [--sha256 <hex>] [--force]
                          Install a precompiled {kind} addon
  list                    List installed {kind} addons
  remove <id>             Remove one installed {kind} addon

Options:
  -h, --help              Show this help and exit

The manifest must declare \"kind\": \"{kind}\"; a mismatch fails before
anything is built, downloaded or staged. Addons are installed under the
config root; 'xtop addon --help' documents the generic interface.
Run 'xtop {kind} <command> --help' for command-specific help."
    )
}

pub(crate) fn kind_install(kind: &str) -> String {
    format!(
        "\
xtop {kind} install - install a runtime {kind} addon

Usage:
  xtop {kind} install <path|git-url> [--force]
  xtop {kind} install --source <path|git-url> [--force]
  xtop {kind} install --binary <url> --manifest <path|url> [--sha256 <hex>] [--force]

Accepts the same options as 'xtop addon install'. --source builds a local
directory or shallow git clone; --binary downloads a precompiled
process_json_v1 or wasm_v1 entrypoint and requires --manifest. A positional
path or URL is a shortcut for --source. The manifest kind must be
\"{kind}\"; otherwise the command fails before anything is built or staged.

Options:
  --source      Local addon directory or git URL to build and install
  --binary      URL or local path of a precompiled addon entrypoint
  --sha256      Expected SHA-256 of the downloaded binary
  --manifest    Manifest path or URL for --binary
  --force       Replace an existing addon
  -h, --help    Show this help and exit"
    )
}

pub(crate) fn kind_list(kind: &str) -> String {
    format!(
        "\
xtop {kind} list - list installed {kind} addons

Usage:
  xtop {kind} list

Prints only addons whose manifest kind is \"{kind}\".

Options:
  -h, --help    Show this help and exit"
    )
}

pub(crate) fn kind_remove(kind: &str) -> String {
    format!(
        "\
xtop {kind} remove - remove one installed {kind} addon

Usage:
  xtop {kind} remove <id>

Removes the installed {kind} addon directory only; addons of other kinds
with the same id are left untouched.

Options:
  -h, --help    Show this help and exit"
    )
}
