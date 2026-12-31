#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
app=dist/PP.app
version=$(plutil -extract CFBundleShortVersionString raw "$app/Contents/Info.plist")
archive="PP-$version-macOS-arm64.zip"
mkdir -p dist/release
codesign --verify --strict --deep "$app"
ditto -c -k --keepParent --norsrc "$app" "dist/release/$archive"
cd dist/release
unzip -tq "$archive"
shasum -a 256 "$archive" > SHA256SUMS
shasum -a 256 -c SHA256SUMS
