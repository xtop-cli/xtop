detect_platform() {
    case "$(uname -s)" in
        Linux) OS_NAME="linux" ;;
        Darwin) OS_NAME="macos" ;;
        CYGWIN*|MINGW*|MSYS*)
            die "On Windows use PowerShell: irm ${REPO_RAW}/install-prebuilt.ps1 | iex"
            ;;
        *) die "unsupported operating system: $(uname -s)" ;;
    esac

    case "$(uname -m)" in
        x86_64|amd64) ARCH_NAME="x86_64" ;;
        aarch64|arm64) ARCH_NAME="aarch64" ;;
        *) die "unsupported architecture: $(uname -m)" ;;
    esac

    case "${OS_NAME}-${ARCH_NAME}" in
        linux-x86_64)
            if is_musl; then
                TARGET_TRIPLE="x86_64-unknown-linux-musl"
            else
                TARGET_TRIPLE="x86_64-unknown-linux-gnu"
            fi
            ;;
        linux-aarch64)
            is_musl && die "no prebuilt musl binary for aarch64 Linux; use install.sh (builds from source)"
            TARGET_TRIPLE="aarch64-unknown-linux-gnu"
            ;;
        macos-x86_64) TARGET_TRIPLE="x86_64-apple-darwin" ;;
        macos-aarch64) TARGET_TRIPLE="aarch64-apple-darwin" ;;
        *) die "no prebuilt binary for ${OS_NAME}-${ARCH_NAME}" ;;
    esac

    log "target: ${TARGET_TRIPLE}"
}

is_musl() {
    if [ -e /lib/ld-musl-x86_64.so.1 ] || [ -e /lib/ld-musl-aarch64.so.1 ]; then
        return 0
    fi
    if command -v ldd >/dev/null 2>&1; then
        ldd --version 2>&1 | grep -qi musl
        return $?
    fi
    return 1
}
