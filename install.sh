#!/usr/bin/env bash
# TMusic10 With MPV — Install Script (Linux)
set -e

BOLD="\033[1m"; RED="\033[0;31m"; GREEN="\033[0;32m"
YELLOW="\033[1;33m"; CYAN="\033[0;36m"; RESET="\033[0m"

ok()   { echo -e "  ${GREEN}✔${RESET}  $1"; }
warn() { echo -e "  ${YELLOW}⚠${RESET}  $1"; }
info() { echo -e "  ${CYAN}→${RESET}  $1"; }

echo ""
echo -e "${CYAN}${BOLD}╔══════════════════════════════════════╗${RESET}"
echo -e "${CYAN}${BOLD}║     TMusic10 With MPV — Install Script    ║${RESET}"
echo -e "${CYAN}${BOLD}╚══════════════════════════════════════╝${RESET}"
echo ""

# ── 1. Cek Rust ──────────────────────────────────────────────────────────
echo -e "${BOLD}[1/5] Rust toolchain...${RESET}"
if command -v cargo &>/dev/null; then
    ok "Rust ditemukan: $(cargo --version)"
else
    info "Rust belum terinstall. Menginstall via rustup..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source "$HOME/.cargo/env"
    ok "Rust selesai diinstall: $(cargo --version)"
fi

# ── 2. Library audio ─────────────────────────────────────────────────────
echo ""
echo -e "${BOLD}[2/5] Library audio (ALSA)...${RESET}"
if [ -f /etc/arch-release ]; then
    sudo pacman -S --needed --noconfirm alsa-lib pkgconf 2>/dev/null || true
elif [ -f /etc/debian_version ]; then
    sudo apt update -qq && sudo apt install -y libasound2-dev pkg-config 2>/dev/null || true
fi
ok "Audio library siap"

# ── 3. YouTube dependencies (yt-dlp + ffmpeg) ────────────────────────────
echo ""
echo -e "${BOLD}[3/5] YouTube dependencies (yt-dlp + ffmpeg)...${RESET}"

NEEDS_INSTALL=false

# ffmpeg
if command -v ffmpeg &>/dev/null; then
    ok "ffmpeg: $(ffmpeg -version 2>&1 | head -1)"
else
    warn "ffmpeg belum terinstall"
    if [ -f /etc/arch-release ]; then
        sudo pacman -S --noconfirm ffmpeg 2>/dev/null || true
    elif [ -f /etc/debian_version ]; then
        sudo apt install -y ffmpeg 2>/dev/null || true
    elif command -v pkg &>/dev/null; then
        pkg install -y ffmpeg 2>/dev/null || true
    fi
    if command -v ffmpeg &>/dev/null; then
        ok "ffmpeg berhasil diinstall"
    else
        warn "Gagal install ffmpeg — install manual: sudo apt install ffmpeg"
        NEEDS_INSTALL=true
    fi
fi

# yt-dlp
if command -v yt-dlp &>/dev/null; then
    ok "yt-dlp: $(yt-dlp --version 2>&1 | head -1)"
else
    warn "yt-dlp belum terinstall"
    # Coba apt dulu, fallback ke pip
    if [ -f /etc/debian_version ]; then
        sudo apt install -y yt-dlp 2>/dev/null || true
    fi
    if ! command -v yt-dlp &>/dev/null; then
        if command -v pip3 &>/dev/null; then
            pip3 install yt-dlp 2>/dev/null && ok "yt-dlp via pip" || true
        elif command -v pip &>/dev/null; then
            pip install yt-dlp 2>/dev/null && ok "yt-dlp via pip" || true
        fi
    fi
    if command -v yt-dlp &>/dev/null; then
        ok "yt-dlp berhasil diinstall: $(yt-dlp --version 2>&1 | head -1)"
    else
        warn "Gagal install yt-dlp — install manual: sudo apt install yt-dlp"
        NEEDS_INSTALL=true
    fi
fi

if [ "$NEEDS_INSTALL" = true ]; then
    echo ""
    warn "Beberapa dependensi YouTube belum terinstall."
    warn "TMusic10 tetap bisa berjalan, tapi fitur YouTube tidak akan aktif."
    warn "Jalankan script ini lagi setelah menginstall dependensi yang dibutuhkan."
fi

# ── 4. Build & Install ──────────────────────────────────────────────────
echo ""
echo -e "${BOLD}[4/5] Build TMusic10...${RESET}"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

# Coba install, fallback ke build biasa
if cargo install --path . 2>/dev/null; then
    ok "TMusic10 terinstall! Jalankan: tmusic10"
else
    warn "cargo install gagal, mencoba cargo build..."
    cargo build --release 2>/dev/null || { warn "Build gagal. Cek error di atas."; exit 1; }
    ok "Build selesai! Binary: target/release/tmusic10"
    info "Agar bisa dipanggil dari mana saja:"
    info "  sudo cp target/release/tmusic10 /usr/local/bin/"
fi

# ── 5. Desktop Entry ────────────────────────────────────────────────────
echo ""
echo -e "${BOLD}[5/5] Desktop Entry...${RESET}"

DESKTOP_DIR="${HOME}/.local/share/applications"
ICON_DIR="${HOME}/.local/share/icons/hicolor/scalable/apps"

mkdir -p "$DESKTOP_DIR" "$ICON_DIR"

# Install icon
if [ -f "$SCRIPT_DIR/assets/tmusic10.svg" ]; then
    cp "$SCRIPT_DIR/assets/tmusic10.svg" "$ICON_DIR/tmusic10.svg"
    ok "Icon terinstall: $ICON_DIR/tmusic10.svg"
fi

# Install desktop entry
if [ -f "$SCRIPT_DIR/assets/tmusic10.desktop" ]; then
    # Update icon path in desktop file to use standard name
    cp "$SCRIPT_DIR/assets/tmusic10.desktop" "$DESKTOP_DIR/tmusic10.desktop"
    ok "Desktop entry terinstall: $DESKTOP_DIR/tmusic10.desktop"
    # Update desktop database if available
    if command -v update-desktop-database &>/dev/null; then
        update-desktop-database "$DESKTOP_DIR" 2>/dev/null || true
    fi
fi

echo ""
echo -e "${GREEN}${BOLD}✔ Installasi selesai!${RESET}"
echo ""
echo -e "  ${CYAN}Menjalankan:${RESET}     tmusic10"
echo -e "  ${CYAN}YouTube search:${RESET}  Tekan ${BOLD}3${RESET} di TMusic10, lalu pilih Search"
echo -e "  ${CYAN}Uninstall:${RESET}       ${BOLD}./uninstall.sh${RESET}"
echo ""
