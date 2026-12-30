download_stdout() {
    if command -v curl >/dev/null 2>&1; then
        curl -fsSL --retry 3 --max-time 30 "$1"
    elif command -v wget >/dev/null 2>&1; then
        wget -qO- --tries=3 --timeout=30 "$1"
    else
        die "curl or wget is required"
    fi
}

download() {
    if command -v curl >/dev/null 2>&1; then
        curl -fsSL --retry 3 --max-time 300 "$1" -o "$2"
    elif command -v wget >/dev/null 2>&1; then
        wget -qO "$2" --tries=3 --timeout=300 "$1"
    else
        die "curl or wget is required"
    fi
}
