# Detect package manager and distribution
detect_distro() {
    if [ -f /etc/os-release ]; then
        . /etc/os-release
        DISTRO="$ID"
        DISTRO_LIKE="${ID_LIKE:-$ID}"
    elif [ -f /etc/arch-release ]; then
        DISTRO="arch"
        DISTRO_LIKE="arch"
    elif [ -f /etc/debian_version ]; then
        DISTRO="debian"
        DISTRO_LIKE="debian"
    elif [ -f /etc/redhat-release ]; then
        DISTRO="rhel"
        DISTRO_LIKE="rhel fedora"
    else
        DISTRO="unknown"
        DISTRO_LIKE="unknown"
    fi
    
    # Detect package manager
    if command -v pacman &> /dev/null; then
        PKG_MANAGER="pacman"
        PKG_INSTALL="sudo pacman -S --noconfirm --needed"
        PKG_UPDATE="sudo pacman -Sy"
    elif command -v apt-get &> /dev/null; then
        PKG_MANAGER="apt"
        PKG_INSTALL="sudo apt-get install -y"
        PKG_UPDATE="sudo apt-get update"
    elif command -v dnf &> /dev/null; then
        PKG_MANAGER="dnf"
        PKG_INSTALL="sudo dnf install -y"
        PKG_UPDATE="sudo dnf check-update || true"
    elif command -v yum &> /dev/null; then
        PKG_MANAGER="yum"
        PKG_INSTALL="sudo yum install -y"
        PKG_UPDATE="sudo yum check-update || true"
    elif command -v zypper &> /dev/null; then
        PKG_MANAGER="zypper"
        PKG_INSTALL="sudo zypper install -y"
        PKG_UPDATE="sudo zypper refresh"
    elif command -v apk &> /dev/null; then
        PKG_MANAGER="apk"
        PKG_INSTALL="sudo apk add"
        PKG_UPDATE="sudo apk update"
    else
        PKG_MANAGER="unknown"
    fi
    
    log_info "Detected distribution: $DISTRO (package manager: $PKG_MANAGER)"
}

# Get package names for different distros
get_build_deps() {
    case "$PKG_MANAGER" in
        pacman)
            echo "base-devel git"
            ;;
        apt)
            echo "build-essential git"
            ;;
        dnf|yum)
            echo "gcc gcc-c++ make git"
            ;;
        zypper)
            echo "gcc gcc-c++ make git"
            ;;
        apk)
            echo "build-base git"
            ;;
        *)
            echo ""
            ;;
    esac
}
