#!/usr/bin/env bash
# =============================================================================
# setup.sh — Instala todos los requisitos para rust_so
# Compatible con: Ubuntu / Debian / Arch / Fedora
# =============================================================================
set -e

GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m'

info()    { echo -e "${GREEN}[INFO]${NC} $1"; }
warning() { echo -e "${YELLOW}[WARN]${NC} $1"; }
error()   { echo -e "${RED}[ERROR]${NC} $1"; exit 1; }

# --- 1. Detectar distro ---
detect_distro() {
    if [ -f /etc/os-release ]; then
        . /etc/os-release
        echo "$ID"
    else
        echo "unknown"
    fi
}

DISTRO=$(detect_distro)
info "Distribución detectada: $DISTRO"

# --- 2. Instalar QEMU ---
install_qemu() {
    if command -v qemu-system-x86_64 &>/dev/null; then
        info "QEMU ya está instalado: $(qemu-system-x86_64 --version | head -1)"
        return
    fi

    info "Instalando QEMU..."
    case "$DISTRO" in
        ubuntu|debian|linuxmint|pop)
            sudo apt-get update -q
            sudo apt-get install -y qemu-system-x86
            ;;
        arch|manjaro|endeavouros)
            sudo pacman -Sy --noconfirm qemu-system-x86
            ;;
        fedora)
            sudo dnf install -y qemu-system-x86
            ;;
        opensuse*|sles)
            sudo zypper install -y qemu-x86
            ;;
        *)
            warning "Distro no reconocida. Instala QEMU manualmente:"
            warning "  https://www.qemu.org/download/"
            ;;
    esac
}

# --- 3. Instalar Rust (rustup) ---
install_rust() {
    if command -v rustup &>/dev/null; then
        info "rustup ya está instalado: $(rustup --version 2>&1)"
        return
    fi

    info "Instalando rustup..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain none
    source "$HOME/.cargo/env"
}

# --- 4. Aplicar toolchain del proyecto (lee rust-toolchain.toml automáticamente) ---
install_toolchain() {
    info "Instalando toolchain Nightly fijada en rust-toolchain.toml..."
    rustup show  # este comando lee rust-toolchain.toml e instala lo necesario
    info "Toolchain lista: $(rustc --version)"
}

# --- 5. Instalar bootimage ---
install_bootimage() {
    if cargo bootimage --version &>/dev/null 2>&1 || cargo install --list | grep -q "^bootimage"; then
        info "bootimage ya está instalado."
        return
    fi

    info "Instalando bootimage..."
    cargo install bootimage
}

# --- Ejecución ---
echo ""
echo "============================================="
echo "  rust_so — Setup de entorno de desarrollo"
echo "============================================="
echo ""

install_qemu
install_rust
# Asegurarse de que cargo esté en PATH
[ -f "$HOME/.cargo/env" ] && source "$HOME/.cargo/env"
install_toolchain
install_bootimage

echo ""
echo -e "${GREEN}✅ Todo listo. Ejecuta el OS con:${NC}"
echo ""
echo "    cargo run"
echo ""
