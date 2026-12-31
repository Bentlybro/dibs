#!/bin/sh
# In a bare container: install the download as a normal person, open it on a
# pretend screen, take a picture, and take it off again.
set -eu
if [ "$(id -u)" = 0 ]; then
    # What any desktop has, plus the pretend screen.
    if command -v apt-get >/dev/null; then
        export DEBIAN_FRONTEND=noninteractive
        apt-get update -q >/dev/null
        apt-get install -yq --no-install-recommends xvfb imagemagick x11-utils libgl1 libegl1 libgl1-mesa-dri libxkbcommon-x11-0 libxcursor1 libxi6 fonts-dejavu-core fontconfig git >/dev/null
    elif command -v dnf >/dev/null; then
        dnf install -yq xorg-x11-server-Xvfb ImageMagick xwininfo mesa-dri-drivers mesa-libGL mesa-libEGL libxkbcommon-x11 libXcursor libXi dejavu-sans-fonts fontconfig git procps-ng >/dev/null
    else
        pacman -Syu --noconfirm --needed xorg-server-xvfb imagemagick xorg-xwininfo mesa libglvnd libxkbcommon-x11 libxcursor libxi ttf-dejavu fontconfig git >/dev/null
    fi
    useradd -m friend
    chmod 777 .
    exec su friend -c "sh $0"
fi

cd "$(dirname "$0")/../.."
mkdir "$HOME/unpacked"
tar -xzf download/dibs-*-linux-x86_64.tar.gz -C "$HOME/unpacked"
unpacked=$(echo "$HOME"/unpacked/*)
"$unpacked/install.sh"
"$HOME/.local/bin/dibs" help >/dev/null

export DISPLAY=:99 LIBGL_ALWAYS_SOFTWARE=1
Xvfb :99 -screen 0 1600x1000x24 >/dev/null 2>&1 &
sleep 2
"$HOME/.local/bin/dibs-app" &
app=$!
for _ in $(seq 30); do
    if xwininfo -name dibs >/dev/null 2>&1; then break; fi
    kill -0 "$app"
    sleep 1
done
sleep 5
kill -0 "$app"
import -window root window.png
# A window that drew nothing is one flat colour.
[ "$(identify -format %k window.png)" -gt 50 ]
kill "$app"
"$unpacked/uninstall.sh"
[ ! -e "$HOME/.local/bin/dibs-app" ]
[ -f "$HOME/.local/share/dibs/board.db" ]
