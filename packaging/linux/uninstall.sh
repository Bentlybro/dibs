#!/bin/sh
# Take dibs off this computer again. Your board stays where it is.
set -eu
data="${XDG_DATA_HOME:-$HOME/.local/share}"
rm -f "$HOME/.local/bin/dibs" "$HOME/.local/bin/dibs-app" \
    "$data/applications/dibs.desktop" "$data/icons/hicolor/256x256/apps/dibs.png"
echo "dibs is gone. Your board is still in $data/dibs"
