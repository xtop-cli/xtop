# Check if running as root
check_root_for_deps() {
    if [ "$EUID" -ne 0 ] && ! sudo -n true 2>/dev/null; then
        log_warn "Installing dependencies may require sudo password"
    fi
}

# Install build dependencies
install_build_deps() {
    local deps
    deps=$(get_build_deps)
    
    if [ -z "$deps" ]; then
        log_warn "Unknown package manager. Please install build dependencies manually."
        log_warn "Required: git and a Rust toolchain (rustup installs it automatically)"
        return 1
    fi
    
    log_info "Installing build dependencies: $deps"
    check_root_for_deps
    
    # Update package database
    $PKG_UPDATE 2>/dev/null || true
    
    # Install packages
    # shellcheck disable=SC2086
    $PKG_INSTALL $deps
    
    log_success "Build dependencies installed"
}

# Check all dependencies
check_all_deps() {
    log_info "Checking dependencies..."
    local missing=0
    
    detect_distro
    
    if ! check_git; then
        ((missing++))
    fi
    
    if ! check_rust; then
        ((missing++))
    fi
    
    # A C toolchain is not required: xtop and its dependencies are pure Rust.
    # git is checked above; cargo is the only remaining hard requirement.
    if [ $missing -gt 0 ]; then
        log_warn "$missing dependencies missing"
        return 1
    else
        log_success "All dependencies satisfied"
        return 0
    fi
}

# Install all required dependencies
install_all_deps() {
    log_info "Installing all dependencies..."
    detect_distro
    
    # Install build dependencies first
    install_build_deps || log_warn "Could not install some build deps, continuing..."
    
    # Install Rust if needed
    if ! check_rust; then
        install_rust
    fi
    
    log_success "All dependencies installed"
}
