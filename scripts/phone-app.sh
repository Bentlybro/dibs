#!/bin/sh
# Build the Android app and put it where dibs hands it to your phone.
# dibs can stay open. The phone shows "Update" as soon as it sees the new version.
set -eu
android=$(cd "$(dirname "$0")/../android" && pwd)
to="${DIBS_HOME:-${XDG_DATA_HOME:-$HOME/.local/share}/dibs}/phone-app"

cd "$android"
nice -n 10 ./gradlew --console=plain --quiet --no-daemon --max-workers=2 :app:assembleRelease

built=app/build/outputs/apk/release
value() { sed -n "s/.*\"$1\": *\"\{0,1\}\([^\",]*\).*/\1/p" "$built/output-metadata.json" | head -n 1; }
mkdir -p "$to"
# Under another name first, so your phone never gets half a file.
cp "$built/$(value outputFile)" "$to/new.tmp"
mv "$to/new.tmp" "$to/dibs-$(value versionCode).apk"
echo "Phone app $(value versionName) is ready. Open dibs on your phone and press Update."
