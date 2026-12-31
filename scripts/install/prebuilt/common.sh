REPO="xtop-cli/xtop"
PROJECT="xtop"
PROJECT_DESC="cross-platform TUI system monitor (prebuilt binary)"
REPO_URL="https://github.com/${REPO}"
REPO_API="https://api.github.com/repos/${REPO}"
REPO_RAW="https://raw.githubusercontent.com/${REPO}/main"
SIGNING_WORKFLOW="${REPO_URL}/.github/workflows/release.yml"
SIGNING_OIDC_ISSUER="https://token.actions.githubusercontent.com"

PREFIX="${PREFIX:-${HOME}/.local}"
BIN_DIR="${BIN_DIR:-${PREFIX}/bin}"
BIN_DIR_OVERRIDE=0
VERSION=""
FLAG_YES=0
FLAG_VERBOSE=1
FLAG_NO_CHECKSUM=0
FLAG_REQUIRE_SIGNATURE=0

TEMP_DIR=""
OS_NAME=""
ARCH_NAME=""
TARGET_TRIPLE=""

log() { [ "${FLAG_VERBOSE}" -eq 1 ] && printf '[%s] %s\n' "${PROJECT}" "$*"; }
ok() { printf '[%s] %s\n' "${PROJECT}" "$*"; }
warn() { printf '[%s] warning: %s\n' "${PROJECT}" "$*" >&2; }
die() { printf '[%s] error: %s\n' "${PROJECT}" "$*" >&2; exit 1; }

cleanup() {
    local code=$?
    if [ -n "${TEMP_DIR}" ] && [ -d "${TEMP_DIR}" ]; then
        rm -rf "${TEMP_DIR}"
    fi
    if [ -n "${HELPER_DIR:-}" ] && [ -d "${HELPER_DIR:-}" ]; then
        rm -rf "${HELPER_DIR}"
    fi
    exit "${code}"
}
trap cleanup EXIT INT TERM HUP
