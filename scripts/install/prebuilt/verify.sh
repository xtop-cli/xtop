sha256_file() {
    local out
    if command -v sha256sum >/dev/null 2>&1; then
        out="$(sha256sum "$1")" || return 1
        printf '%s\n' "${out%% *}"
    elif command -v shasum >/dev/null 2>&1; then
        out="$(shasum -a 256 "$1")" || return 1
        printf '%s\n' "${out%% *}"
    elif command -v openssl >/dev/null 2>&1; then
        out="$(openssl dgst -sha256 "$1")" || return 1
        printf '%s\n' "${out##* }"
    else
        return 1
    fi
}

verify_checksum() {
    local archive="$1" sums="$2" expected actual
    expected="$(awk -v f="$(basename "${archive}")" '$2 == f { print $1; exit }' "${sums}")"
    [ -n "${expected}" ] || die "SHA256SUMS does not list $(basename "${archive}")"

    actual="$(sha256_file "${archive}")" || die "no SHA-256 tool found (sha256sum, shasum or openssl)"
    [ "${expected}" = "${actual}" ] || die "checksum mismatch for $(basename "${archive}")"
    ok "checksum verified"
}

verify_signature() {
    local sums="$1"
    local bundle_url="${REPO_URL}/releases/download/v${VERSION}/SHA256SUMS.bundle"
    local bundle="${TEMP_DIR}/SHA256SUMS.bundle"

    if ! download "${bundle_url}" "${bundle}" 2>/dev/null || [ ! -s "${bundle}" ]; then
        if [ "${FLAG_REQUIRE_SIGNATURE}" -eq 1 ]; then
            die "--require-signature was given but SHA256SUMS.bundle is missing for v${VERSION}"
        fi
        warn "signature bundle unavailable; SHA-256 only"
        return 0
    fi

    if ! command -v cosign >/dev/null 2>&1; then
        if [ "${FLAG_REQUIRE_SIGNATURE}" -eq 1 ]; then
            die "--require-signature was given but cosign is not installed"
        fi
        warn "cosign is not installed; signature NOT verified (SHA-256 already checked)"
        return 0
    fi

    cosign verify-blob \
        --bundle "${bundle}" \
        --certificate-identity "${SIGNING_WORKFLOW}@refs/tags/v${VERSION}" \
        --certificate-oidc-issuer "${SIGNING_OIDC_ISSUER}" \
        "${sums}" >/dev/null 2>&1 \
        || die "cosign signature verification failed"
    ok "signature verified"
}
