#!/bin/sh
# Build dibs and put it in ~/.local/bin, with an entry in the apps menu.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)

if pgrep -u "$(id -u)" -x dibs-app >/dev/null 2>&1; then
    echo 'dibs is open. Close it first, then run this again.' >&2
    exit 1
fi

cd "$root"
nice -n 10 cargo build --release --locked -p dibs-app -p dibs-cli

"$(scripts/package-linux.sh)/install.sh"

# The phone app too, when this computer can build it. Not having it is no reason to fail.
if [ -n "${ANDROID_HOME:-}" ]; then
    echo 'Building the phone app...'
    "$root/scripts/phone-app.sh" || echo 'The phone app was left as it was.'
fi
