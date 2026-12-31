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
cp Assets/Rust-licenses.txt "$res/Engine/licenses/"
cp LICENSE "$res/Engine/licenses/PP-MIT.txt"
for size in 16 32 128 256 512; do
  sips -z "$size" "$size" Assets/PP.png --out "$icons/icon_${size}x${size}.png" >/dev/null
  sips -z "$((2*size))" "$((2*size))" Assets/PP.png --out "$icons/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$icons" -o "$res/PP.icns"
cp Info.plist "$app/Contents/"
MACOSX_DEPLOYMENT_TARGET=$(plutil -extract LSMinimumSystemVersion raw Info.plist)
export MACOSX_DEPLOYMENT_TARGET
target=aarch64-apple-darwin
cargo build --release --locked --offline --bin pp --target "$target" --target-dir "$tmp/rust"
install -m 755 "$tmp/rust/$target/release/pp" "$app/Contents/MacOS/PP"
codesign --sign - --identifier local.lilt.mac "$app"
codesign --verify --strict "$app"
codesign --verify --deep --strict "$app"
# A directory merge would leave removed resources inside the signed bundle.
dest="$out/PP.app"
if [[ -e "$dest" ]]; then
  [[ ! -L "$dest" && "$(plutil -extract CFBundleIdentifier raw "$dest/Contents/Info.plist")" == local.lilt.mac ]] || exit 1
  mv "$dest" "$tmp/previous.app"
fi
if ! mv "$app" "$dest"; then
  if [[ -d "$tmp/previous.app" ]]; then mv "$tmp/previous.app" "$dest"; fi
  exit 1
fi
