#!/bin/bash

# xtop installer
# Installs xtop by building from source with automatic dependency detection and installation

set -euo pipefail

HELPER_DIR=""
SCRIPT_DIR=""

cleanup_helpers() {
    local code=$?
    if [ -n "${HELPER_DIR:-}" ] && [ -d "${HELPER_DIR:-}" ]; then
        rm -rf "${HELPER_DIR}"
    fi
    exit "$code"
}

if [ -n "${BASH_SOURCE[0]:-}" ] && [ -f "${BASH_SOURCE[0]}" ]; then
    SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
fi

if [ -n "$SCRIPT_DIR" ] && [ -f "$SCRIPT_DIR/scripts/install/common.sh" ]; then
    LIB_DIR="$SCRIPT_DIR/scripts/install"
else
    LIB_DIR="$(mktemp -d)"
    HELPER_DIR="$LIB_DIR"
    trap cleanup_helpers EXIT INT TERM HUP
    helper_base="https://raw.githubusercontent.com/xtop-cli/xtop/main/scripts/install"
    for helper in common.sh distro.sh deps.sh toolchain.sh build.sh uninstall.sh help.sh; do
        curl -fsSL "$helper_base/$helper" -o "$LIB_DIR/$helper" </dev/null || exit 1
    done
fi

. "$LIB_DIR/common.sh"
. "$LIB_DIR/distro.sh"
. "$LIB_DIR/deps.sh"
. "$LIB_DIR/toolchain.sh"
. "$LIB_DIR/build.sh"
. "$LIB_DIR/uninstall.sh"
. "$LIB_DIR/help.sh"

# Parse arguments
main() {
    case "${1:-}" in
        --help|-h)
            show_help
            ;;
        --version|-v)
            echo "$APP_NAME installer v$VERSION"
            ;;
        --check-deps)
            check_all_deps
            ;;
        --install-deps)
            install_all_deps
            ;;
        --with-runtime-widgets)
            log_info "WASM widget addons use the external xtop-wasm-host helper; no extra features needed."
            do_install
            ;;
        --uninstall)
            do_uninstall
            ;;
        "")
            do_install
            ;;
        *)
            log_error "Unknown option: $1"
            echo "Use --help for usage information"
            exit 1
            ;;
    esac
}

main "$@"
exit 0
