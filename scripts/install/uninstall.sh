# Uninstall xtop
do_uninstall() {
    log_info "Uninstalling $APP_NAME..."
    
    if [ -f "$INSTALL_DIR/$APP_NAME" ]; then
        if [ -w "$INSTALL_DIR" ]; then
            rm -f "$INSTALL_DIR/$APP_NAME"
        else
            sudo rm -f "$INSTALL_DIR/$APP_NAME"
        fi
        log_success "$APP_NAME uninstalled successfully"
    else
        log_warn "$APP_NAME is not installed in $INSTALL_DIR"
    fi
}
