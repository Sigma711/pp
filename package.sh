#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
app=dist/PP.app
version=$(plutil -extract CFBundleShortVersionString raw "$app/Contents/Info.plist")
archive="PP-$version-macOS-arm64.zip"
mkdir -p dist/release
codesign --verify --strict --deep "$app"
ditto -c -k --keepParent --norsrc "$app" "dist/release/$archive"
./scripts/dmg.sh
PP_TEST_UPDATE_VERSION="$version" PP_TEST_UPDATE_ARCHIVE="$PWD/dist/release/$archive" \
    cargo test --locked --offline release_zip_can_be_staged_and_swapped -- --ignored
cd dist/release
unzip -tq "$archive"
shasum -a 256 "$archive" "PP-$version-macOS-arm64.dmg" > SHA256SUMS
shasum -a 256 -c SHA256SUMS
