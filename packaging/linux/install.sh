#!/bin/sh
# Put dibs in ~/.local/bin, with an entry in the apps menu. Needs no sudo.
# Run it again with a newer download to update. Your board stays.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
bin="$HOME/.local/bin"
data="${XDG_DATA_HOME:-$HOME/.local/share}"

if [ "$(uname -m)" != x86_64 ]; then
    echo "This download is for 64-bit Intel and AMD, and this computer is $(uname -m)." >&2
    exit 1
fi
if command -v pgrep >/dev/null 2>&1 && pgrep -u "$(id -u)" -x dibs-app >/dev/null 2>&1; then
    echo 'dibs is open. Close it first, then run this again.' >&2
    exit 1
fi

mkdir -p "$bin" "$data/applications" "$data/icons/hicolor/256x256/apps"
install -m755 "$here/dibs" "$here/dibs-app" "$bin"
install -m644 "$here/dibs.png" "$data/icons/hicolor/256x256/apps/dibs.png"
cat > "$data/applications/dibs.desktop" <<END
[Desktop Entry]
Type=Application
Name=dibs
Comment=A board that Claude Code workers pick cards from
Exec="$bin/dibs-app"
Icon=dibs
Terminal=false
Categories=Development;
StartupWMClass=dibs
END

echo "Installed to $bin"
case ":$PATH:" in
    *":$bin:"*) echo 'Open dibs from your apps menu, or run: dibs-app' ;;
    *)
        echo "Open dibs from your apps menu, or run: $bin/dibs-app"
        echo "Add $bin to your PATH to use the dibs command in a terminal."
        ;;
esac
