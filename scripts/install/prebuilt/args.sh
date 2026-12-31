usage() {
    cat <<EOF
${PROJECT} - ${PROJECT_DESC}

Usage:
  curl -fsSL ${REPO_RAW}/install-prebuilt.sh | bash
  bash install-prebuilt.sh [options]

Options:
  -h, --help              Show this help and exit
  -p, --prefix <dir>      Install prefix (default: \${HOME}/.local)
  -b, --bin-dir <dir>     Binary directory (default: \${PREFIX}/bin)
  -y, --yes               Non-interactive (accepted for scripting)
  -q, --quiet             Minimal output
      --version <ver>     Install a specific version (e.g. 0.1.0); default: latest
      --no-checksum       Disable SHA-256 and signature verification (dangerous)
      --require-signature Abort unless cosign verifies the release signature

Environment variables:
  PREFIX                  Same as --prefix
  BIN_DIR                 Same as --bin-dir

Verification:
  The installer always downloads the release SHA256SUMS and refuses to
  install when the archive is not listed or the hash does not match. When
  cosign is installed and the release publishes SHA256SUMS.bundle, the
  keyless signature is verified too. Without cosign the install continues
  after the SHA-256 check unless --require-signature is given.

Examples:
  # Latest release
  curl -fsSL ${REPO_RAW}/install-prebuilt.sh | bash

  # Specific version
  curl -fsSL ${REPO_RAW}/install-prebuilt.sh | bash -s -- --version 0.1.0

  # System-wide, non-interactive
  bash install-prebuilt.sh --prefix /usr/local --yes
EOF
    exit 0
}

parse_args() {
    while [ $# -gt 0 ]; do
        case "$1" in
            -h|--help) usage ;;
            -y|--yes) FLAG_YES=1 ;;
            -q|--quiet) FLAG_VERBOSE=0 ;;
            --no-checksum) FLAG_NO_CHECKSUM=1 ;;
            --require-signature) FLAG_REQUIRE_SIGNATURE=1 ;;
            --version)
                shift
                [ $# -gt 0 ] || die "--version needs a value"
                VERSION="$1"
                ;;
            -p|--prefix)
                shift
                [ $# -gt 0 ] || die "--prefix needs a value"
                PREFIX="$1"
                [ "${BIN_DIR_OVERRIDE}" -eq 1 ] || BIN_DIR="${PREFIX}/bin"
                ;;
            -b|--bin-dir)
                shift
                [ $# -gt 0 ] || die "--bin-dir needs a value"
                BIN_DIR="$1"
                BIN_DIR_OVERRIDE=1
                ;;
            --) shift; break ;;
            -*) die "unknown option: $1 (use --help)" ;;
            *) break ;;
        esac
        shift
    done
}
