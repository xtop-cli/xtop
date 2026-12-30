install_binary() {
    local archive="$1"
    local stage="${TEMP_DIR}/stage"
    local bin dest tmp

    mkdir -p "${stage}"
    tar -xzf "${archive}" -C "${stage}" || die "cannot extract $(basename "${archive}")"

    bin="$(find "${stage}" -type f -name "${PROJECT}" | head -n 1)"
    [ -n "${bin}" ] || die "archive does not contain ${PROJECT}"

    mkdir -p "${BIN_DIR}"
    dest="${BIN_DIR}/${PROJECT}"
    tmp="${BIN_DIR}/.${PROJECT}.tmp.$$"

    cp "${bin}" "${tmp}" || die "cannot write to ${BIN_DIR}"
    chmod 755 "${tmp}"
    mv -f "${tmp}" "${dest}" || die "cannot install ${dest}"

    ok "installed: ${dest}"
}
