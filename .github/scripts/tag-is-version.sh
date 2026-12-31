#!/bin/bash
# A tag must match the version in Cargo.toml, which dibs shows under Help.
set -euo pipefail
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
if [ "$GITHUB_REF_TYPE" = tag ] && [ "$GITHUB_REF_NAME" != "v$version" ]; then
    echo "The tag is $GITHUB_REF_NAME, but Cargo.toml says $version." >&2
    exit 1
fi
