#!/usr/bin/env bash
# xtop - prebuilt installer
# Downloads a precompiled binary from GitHub Releases, verifies it and
# installs it. No Rust toolchain and no compilation required.
#
# Usage:
#   curl -fsSL https://raw.githubusercontent.com/xtop-cli/xtop/main/install-prebuilt.sh | bash
#   bash install-prebuilt.sh --version 0.1.0
#   bash install-prebuilt.sh --prefix /usr/local --yes
#
# The installer verifies the release SHA256SUMS and, when cosign is available,
# the keyless signature bundle. Pass --require-signature to make cosign
# mandatory.

set -euo pipefail

HELPER_DIR=""
SCRIPT_DIR=""

if [ -n "${BASH_SOURCE[0]:-}" ] && [ -f "${BASH_SOURCE[0]}" ]; then
    SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
fi

if [ -n "$SCRIPT_DIR" ] && [ -f "$SCRIPT_DIR/scripts/install/prebuilt/common.sh" ]; then
    LIB_DIR="$SCRIPT_DIR/scripts/install/prebuilt"
else
    LIB_DIR="$(mktemp -d)"
    HELPER_DIR="$LIB_DIR"
    trap 'rm -rf "${HELPER_DIR:-}"' EXIT
    helper_base="https://raw.githubusercontent.com/xtop-cli/xtop/main/scripts/install/prebuilt"
    for helper in common.sh platform.sh download.sh release.sh verify.sh install.sh args.sh; do
        curl -fsSL "$helper_base/$helper" -o "$LIB_DIR/$helper" </dev/null || exit 1
    done
fi

. "$LIB_DIR/common.sh"
. "$LIB_DIR/platform.sh"
. "$LIB_DIR/download.sh"
. "$LIB_DIR/release.sh"
. "$LIB_DIR/verify.sh"
. "$LIB_DIR/install.sh"
. "$LIB_DIR/args.sh"

main() {
    local asset asset_url sums_url

    parse_args "$@"
    detect_platform
    resolve_version

    TEMP_DIR="$(mktemp -d "${TMPDIR:-/tmp}/${PROJECT}.XXXXXX")"
    asset="${PROJECT}-${VERSION}-${TARGET_TRIPLE}.tar.gz"
    asset_url="${REPO_URL}/releases/download/v${VERSION}/${asset}"
    sums_url="${REPO_URL}/releases/download/v${VERSION}/SHA256SUMS"

    log "downloading ${asset}..."
    download "${asset_url}" "${TEMP_DIR}/${asset}" || die "download failed: ${asset_url}"

    if [ "${FLAG_NO_CHECKSUM}" -eq 1 ]; then
        warn "checksum and signature verification disabled (--no-checksum)"
    else
        download "${sums_url}" "${TEMP_DIR}/SHA256SUMS" \
            || die "cannot download SHA256SUMS for v${VERSION}"
        verify_checksum "${TEMP_DIR}/${asset}" "${TEMP_DIR}/SHA256SUMS"
        verify_signature "${TEMP_DIR}/SHA256SUMS"
    fi

    install_binary "${TEMP_DIR}/${asset}"

    case ":${PATH}:" in
        *":${BIN_DIR}:"*) ;;
        *)
            warn "${BIN_DIR} is not on PATH"
            printf '  add it to your shell profile:\n    export PATH="%s:$PATH"\n' "${BIN_DIR}" >&2
            ;;
    esac

    ok "installation complete. Run '${PROJECT}' to start."
}

main "$@"
