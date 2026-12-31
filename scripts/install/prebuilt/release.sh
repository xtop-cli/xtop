validate_version() {
    printf '%s\n' "$1" | grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+([-.][0-9A-Za-z.-]+)?$'
}

resolve_version() {
    local url json tag
    if [ -n "${VERSION}" ]; then
        validate_version "${VERSION}" \
            || die "invalid --version '${VERSION}': expected a dotted version such as 0.1.0"
        url="${REPO_API}/releases/tags/v${VERSION}"
    else
        url="${REPO_API}/releases/latest"
    fi

    log "resolving release..."
    json="$(download_stdout "${url}")" || die "cannot reach ${url}"

    tag="$(printf '%s' "${json}" \
        | grep -o '"tag_name"[[:space:]]*:[[:space:]]*"[^"]*"' \
        | head -n 1 \
        | sed 's/.*"tag_name"[[:space:]]*:[[:space:]]*"//; s/"$//')" || tag=""
    [ -n "${tag}" ] || die "release metadata does not include a tag_name"

    tag="${tag#v}"
    validate_version "${tag}" || die "release tag '${tag}' is not a valid version"

    if [ -n "${VERSION}" ] && [ "${VERSION}" != "${tag}" ]; then
        die "requested v${VERSION} does not match release tag v${tag}"
    fi

    VERSION="${tag}"
    log "release: v${VERSION}"
}
