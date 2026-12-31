#!/bin/sh
# Put a finished Linux build in one folder, ready to install or to pack up.
# Prints where.   scripts/package-linux.sh [folder with the programs]
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
built="${1:-$root/target/release}"
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$root/Cargo.toml" | head -n 1)
to="$root/target/package/dibs-$version-linux-x86_64"

rm -rf "$to"
mkdir -p "$to"
install -m755 "$built/dibs" "$built/dibs-app" "$root/packaging/linux/install.sh" "$root/packaging/linux/uninstall.sh" "$to"
install -m644 "$root/crates/app/assets/dibs.png" "$root/packaging/START-HERE.txt" "$root/LICENSE" "$to"
if [ -f "$root/target/THIRD-PARTY.txt" ]; then
    install -m644 "$root/target/THIRD-PARTY.txt" "$to"
fi
echo "$to"
