# Build and install xtop
do_install() {
    local source_dir=""
    local cleanup_temp=false
    
    echo -e "${BOLD}${GREEN}"
    echo "╔══════════════════════════════════════╗"
    echo "║         Installing $APP_NAME            ║"
    echo "╚══════════════════════════════════════╝"
    echo -e "${NC}"
    
    detect_distro
    
    # Check and install dependencies if missing
    if ! check_all_deps; then
        log_info "Installing missing dependencies..."
        install_all_deps
    fi
    
    # Verify cargo is available
    if ! command -v cargo &> /dev/null; then
        log_error "Cargo is still not available after installation attempts"
        log_error "Please install Rust manually: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
        exit 1
    fi
    
    # Determine source directory
    if [ -f "Cargo.toml" ] && grep -q "name.*=.*\"$APP_NAME\"" Cargo.toml 2>/dev/null; then
        # Running from project directory
        log_info "Building from current directory..."
        source_dir="$(pwd)"
    else
        # Clone from remote
        log_info "Cloning repository..."
        TEMP_DIR=$(mktemp -d)
        cleanup_temp=true
        
        if ! git clone --depth 1 "$REPO_URL" "$TEMP_DIR/$APP_NAME"; then
            log_error "Failed to clone repository from $REPO_URL"
            rm -rf "$TEMP_DIR"
            exit 1
        fi
        
        source_dir="$TEMP_DIR/$APP_NAME"
    fi
    
    # Build the project
    log_info "Building $APP_NAME (this may take a moment)..."
    cd "$source_dir"
    
    if ! cargo build --release; then
        log_error "Build failed"
        [ "$cleanup_temp" = true ] && rm -rf "$TEMP_DIR"
        exit 1
    fi
    
    log_success "Build completed"
    
    # Install binary
    log_info "Installing binary to $INSTALL_DIR..."
    
    if [ ! -f "target/release/$APP_NAME" ]; then
        log_error "Binary not found at target/release/$APP_NAME"
        [ "$cleanup_temp" = true ] && rm -rf "$TEMP_DIR"
        exit 1
    fi
    
    if [ -w "$INSTALL_DIR" ]; then
        cp "target/release/$APP_NAME" "$INSTALL_DIR/$APP_NAME"
        chmod +x "$INSTALL_DIR/$APP_NAME"
    else
        log_info "Requesting sudo to install to $INSTALL_DIR"
        sudo cp "target/release/$APP_NAME" "$INSTALL_DIR/$APP_NAME"
        sudo chmod +x "$INSTALL_DIR/$APP_NAME"
    fi
    
    # Cleanup
    [ "$cleanup_temp" = true ] && rm -rf "$TEMP_DIR"
    
    echo ""
    log_success "$APP_NAME installed successfully!"
    echo -e "Run it with: ${BOLD}$APP_NAME${NC}"
    
    # Verify binary exists (don't run it as it may be interactive)
    if [ -x "$INSTALL_DIR/$APP_NAME" ]; then
        log_success "Binary installed at $INSTALL_DIR/$APP_NAME"
    fi
}
