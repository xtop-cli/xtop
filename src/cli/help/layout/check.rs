//! Layout validation help text.

pub(crate) const LAYOUT_CHECK: &str = "\
xtop layout check - validate a layout file

Usage:
  xtop layout check <file.jsonc|file.json>

Runs the same parser used at runtime and reports structural validity. It
does not check whether widget ids resolve in the current kernel build.

Options:
  -h, --help    Show this help and exit";
