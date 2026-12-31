# Check if git is installed
check_git() {
    if command -v git &> /dev/null; then
        log_success "git is installed"
        return 0
    else
        log_warn "git is not installed"
        return 1
    fi
}

# Check if Rust/Cargo is installed
check_rust() {
    if command -v cargo &> /dev/null; then
        local version
        version=$(cargo --version)
        log_success "Cargo is installed: $version"
        return 0
    else
        log_warn "Cargo (Rust) is not installed"
        return 1
    fi
}

# Install Rust via rustup
install_rust() {
    log_info "Installing Rust via rustup..."
    
    if command -v rustup &> /dev/null; then
        log_info "rustup found, updating..."
        rustup update stable
    else
        # Install rustup (handle both direct execution and curl|bash)
        # Download the script first, then execute it
        local rustup_script
        rustup_script=$(mktemp)
        curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs -o "$rustup_script"
        chmod +x "$rustup_script"
        
        # Run with -y for non-interactive mode
        sh "$rustup_script" -y --default-toolchain stable
        rm -f "$rustup_script"
        
        # Add cargo to PATH for current session (avoid 'source' which can cause issues with curl|bash)
        export PATH="$HOME/.cargo/bin:$PATH"
    fi
    
    # Verify installation
    if command -v cargo &> /dev/null; then
        log_success "Rust installed successfully"
        return 0
    else
        log_error "Failed to install Rust"
        return 1
    fi
}
