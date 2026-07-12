#!/usr/bin/env bash
# TMusic10 With MPV — Uninstall Script

set -e

BOLD="\033[1m"; RED="\033[0;31m"; GREEN="\033[0;32m"
YELLOW="\033[1;33m"; CYAN="\033[0;36m"; RESET="\033[0m"

ok()   { echo -e "  ${GREEN}✔${RESET}  $1"; }
warn() { echo -e "  ${YELLOW}⚠${RESET}  $1"; }
info() { echo -e "  ${CYAN}→${RESET}  $1"; }

echo ""
echo -e "${CYAN}${BOLD}╔══════════════════════════════════╗${RESET}"
echo -e "${CYAN}${BOLD}║     TMusic10 With MPV — Uninstall Script    ║${RESET}"
echo -e "${CYAN}${BOLD}╚══════════════════════════════════╝${RESET}"
echo ""

# 1. Binary
CARGO_BIN="${HOME}/.cargo/bin/tmusic10"
echo -e "${BOLD}[1/5] Binary...${RESET}"
if [ -f "$CARGO_BIN" ]; then
    if command -v cargo &>/dev/null && cargo uninstall tmusic10 2>/dev/null; then
        ok "Dihapus via cargo uninstall"
    else
        rm -f "$CARGO_BIN"
        ok "Dihapus manual: $CARGO_BIN"
    fi
else
    warn "Binary tidak ditemukan di $CARGO_BIN"
fi

# 2. Desktop entry & icon
echo ""
echo -e "${BOLD}[2/5] Desktop entry & icon...${RESET}"
DESKTOP_FILE="${HOME}/.local/share/applications/tmusic10.desktop"
ICON_FILE="${HOME}/.local/share/icons/hicolor/scalable/apps/tmusic10.svg"
if [ -f "$DESKTOP_FILE" ]; then
    rm -f "$DESKTOP_FILE"
    ok "Desktop entry dihapus"
fi
if [ -f "$ICON_FILE" ]; then
    rm -f "$ICON_FILE"
    ok "Icon dihapus"
fi
if [ ! -f "$DESKTOP_FILE" ] && [ ! -f "$ICON_FILE" ]; then
    warn "Tidak ada desktop entry ditemukan"
fi

# 3. Build artifacts
echo ""
echo -e "${BOLD}[3/5] Build artifacts...${RESET}"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
if [ -d "$SCRIPT_DIR/target" ]; then
    rm -rf "$SCRIPT_DIR/target"
    ok "Folder target/ dihapus"
else
    warn "target/ tidak ditemukan"
fi

# 4. Data playlist & library cache
echo ""
echo -e "${BOLD}[4/5] Data playlist & library cache...${RESET}"
PLAYLIST_DIR="${HOME}/.tmusic10_playlists"
if [ -d "$PLAYLIST_DIR" ]; then
    rm -rf "$PLAYLIST_DIR"
    ok "Data playlist & library cache dihapus: $PLAYLIST_DIR"
else
    warn "Tidak ada data playlist ditemukan"
fi

# 5. Folder project
echo ""
echo -e "${BOLD}[5/5] Hapus folder project?${RESET}"
echo -e "  ${YELLOW}$SCRIPT_DIR${RESET}"
echo -e "  ${YELLOW}⚠  ~/Music TIDAK akan dihapus.${RESET}"
echo ""
read -rp "  Hapus folder project? [y/N] " CONFIRM
if [[ "${CONFIRM,,}" == "y" || "${CONFIRM,,}" == "yes" ]]; then
    cd "$(dirname "$SCRIPT_DIR")"
    rm -rf "$SCRIPT_DIR"
    ok "Folder project dihapus"
else
    info "Folder project dipertahankan"
fi

echo ""
echo -e "${GREEN}${BOLD}✔ Uninstall selesai. ~/Music tidak berubah.${RESET}"
echo ""
