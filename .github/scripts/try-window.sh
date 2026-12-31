#!/bin/bash
# Install dibs as a person would, open it on a pretend screen with an empty
# board, and take a picture. Fails when it doesn't stay open.
set -euo pipefail
sudo apt-get update -q
sudo apt-get install -yq --no-install-recommends xvfb imagemagick x11-apps x11-utils libgl1-mesa-dri libxkbcommon-x11-0 fonts-noto-core fontconfig > /dev/null
scripts/install.sh

export DIBS_HOME=$RUNNER_TEMP/dibs DISPLAY=:99 LIBGL_ALWAYS_SOFTWARE=1
unset WAYLAND_DISPLAY
mkdir -p "$RUNNER_TEMP/my-project"
"$HOME/.local/bin/dibs" --help > /dev/null
Xvfb :99 -screen 0 1600x1000x24 &
screen=$!
trap 'kill $screen' EXIT
sleep 2

"$HOME/.local/bin/dibs-app" &
app=$!
for _ in $(seq 30); do
    if xwininfo -name dibs > /dev/null 2>&1; then break; fi
    kill -0 "$app"
    sleep 1
done
sleep 5
kill -0 "$app"
import -window root window.png
# A window that drew nothing is one flat colour.
[ "$(identify -format %k window.png)" -gt 50 ]
[ "$(stat -c %a "$DIBS_HOME")" = 700 ]
kill "$app"
