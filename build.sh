#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
out=${1:-"$PWD/dist"}
mkdir -p "$out"
tmp=$(mktemp -d "$out/.build.XXXXXX")
trap 'rm -r "$tmp"' EXIT
app="$tmp/PP.app"
res="$app/Contents/Resources"
icons="$tmp/PP.iconset"
mkdir -p "$app/Contents/MacOS" "$res" "$icons"
cp Assets/PP.png "$res"
cp Assets/languages.tsv "$res"
ditto Resources "$res"
test -s dist/Engine/model.gguf || { echo "Run ./fetch-model.sh dist/Engine first" >&2; exit 1; }
ditto dist/Engine "$res/Engine"
cp Assets/regex-lite-MIT.txt "$res/Engine/licenses/"
cp LICENSE "$res/Engine/licenses/PP-MIT.txt"
for size in 16 32 128 256 512; do
  sips -z "$size" "$size" Assets/PP.png --out "$icons/icon_${size}x${size}.png" >/dev/null
  sips -z "$((2*size))" "$((2*size))" Assets/PP.png --out "$icons/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$icons" -o "$res/PP.icns"
cp Info.plist "$app/Contents/"
cargo build --release --locked --offline --target-dir "$tmp/rust"
swiftc -target arm64-apple-macosx27.0 -swift-version 5 -module-cache-path "$tmp/modules" -import-objc-header Mac/PPCore.h -O Mac/*.swift "$tmp/rust/release/libpp_core.a" -o "$app/Contents/MacOS/PP"
codesign --sign - --identifier local.lilt.mac "$app"
codesign --verify --strict "$app"
ditto "$app" "$out/PP.app"
codesign --verify --deep --strict "$out/PP.app"
