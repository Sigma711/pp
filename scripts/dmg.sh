#!/bin/bash
set -euo pipefail

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
app="$repo/dist/PP.app"
release="${1:-$repo/dist/release}"
info="$app/Contents/Info.plist"

if [[ ! -f "$info" ]]; then
    echo "PP.app was not found at $app. Run ./build.sh first." >&2
    exit 1
fi

version="$(plutil -extract CFBundleShortVersionString raw "$info")"
if [[ ! "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    echo "Invalid CFBundleShortVersionString in $info" >&2
    exit 1
fi

if [[ "$(lipo -archs "$app/Contents/MacOS/PP")" != arm64 ]]; then
    echo "The application must be an arm64 build." >&2
    exit 1
fi
codesign --verify --deep --strict "$app"

mkdir -p "$release"
release="$(cd "$release" && pwd)"
destination="$release/PP-$version-macOS-arm64.dmg"
if [[ -d "$destination" ]]; then
    echo "The output path is already a directory: $destination" >&2
    exit 1
fi

scratch="$(mktemp -d "$release/.pp-dmg.XXXXXXXX")"
stage="$scratch/contents"
mountpoint="$scratch/mount"
image="$scratch/PP.dmg"
mounted=false

cleanup() {
    local status=$?
    if "$mounted" && ! hdiutil detach "$mountpoint" >/dev/null; then
        echo "Could not detach the verification volume at $mountpoint." >&2
        return 1
    fi
    rm -r -- "$scratch"
    return "$status"
}
trap cleanup EXIT
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM

mkdir "$stage" "$mountpoint"
ditto "$app" "$stage/PP.app"
ln -s /Applications "$stage/Applications"
hdiutil create -srcfolder "$stage" -fs HFS+ -volname PP -format UDRO -nospotlight "$image"

hdiutil attach -readonly -nobrowse -noautoopen -mountpoint "$mountpoint" "$image" >/dev/null
mounted=true
if [[ "$(readlink "$mountpoint/Applications")" != /Applications ]]; then
    echo "The Applications link in the image is missing or incorrect." >&2
    exit 1
fi
codesign --verify --deep --strict "$mountpoint/PP.app"
hdiutil detach "$mountpoint" >/dev/null
mounted=false

mv -fh "$image" "$destination"
printf 'Created %s\n' "$destination"
