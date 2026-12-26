#!/bin/sh
# Installs Spotifast Tweaks for the current user, without root:
#   ./install-linux.sh             installs or updates
#   ./install-linux.sh --uninstall removes it, keeping settings
set -eu
cd "$(dirname "$0")"
bin="$HOME/.local/bin"
data="${XDG_DATA_HOME:-$HOME/.local/share}"
desktop="$data/applications/spotifast-tweaks.desktop"
icon="$data/icons/hicolor/scalable/apps/spotifast-tweaks.svg"

# The name this program had until 0.19.0-plus.1.
rm -f "$bin/spotifast-lyrics-plus" "$data/applications/spotifast-lyrics-plus.desktop" \
    "$data/icons/hicolor/scalable/apps/spotifast-lyrics-plus.svg"

if [ "${1:-}" = "--uninstall" ]; then
    rm -f "$bin/spotifast-tweaks" "$desktop" "$icon"
    echo "Removed."
    exit 0
fi

mkdir -p "$bin" "$(dirname "$desktop")" "$(dirname "$icon")"
install -m 755 spotifast "$bin/spotifast-tweaks"
install -m 644 spotifast.svg "$icon"
sed -e "s|^Exec=spotifast|Exec=\"$bin/spotifast-tweaks\"|" \
    -e "s|^TryExec=.*|TryExec=$bin/spotifast-tweaks|" \
    -e "s|^Icon=.*|Icon=spotifast-tweaks|" \
    -e "s|^Name=.*|Name=Spotifast Tweaks|" spotifast.desktop > "$desktop"
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$data/applications" || true
fi
echo "Installed. Start it from the menu, or run $bin/spotifast-tweaks"
