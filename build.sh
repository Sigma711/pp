#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
identity=${PP_CODESIGN_IDENTITY:-}
team=${PP_APPLE_TEAM_ID:-}
keychain=${PP_CODESIGN_KEYCHAIN:-}
fingerprint=${PP_SELF_SIGNED_SHA1:-}
if [[ -n "$fingerprint" ]]; then
  if [[ ! "$fingerprint" =~ ^[A-F0-9]{40}$ || -n "$team" ||
        ( -n "$identity" && "$identity" != "$fingerprint" ) ]]; then
    echo "Self-signing requires one matching certificate fingerprint and no Apple team." >&2
    exit 1
  fi
  identity=$fingerprint
elif [[ -n "$identity$team$keychain" ]]; then
  if [[ -z "$identity" || "$identity" == - || ! "$team" =~ ^[A-Z0-9]{10}$ ]]; then
    echo "Developer ID signing requires PP_CODESIGN_IDENTITY and a valid PP_APPLE_TEAM_ID." >&2
    exit 1
  fi
fi
out=${1:-"$PWD/dist"}
mkdir -p "$out"
tmp=$(mktemp -d "$out/.build.XXXXXX")
trap 'rm -r "$tmp"' EXIT
app="$tmp/PP.app"
res="$app/Contents/Resources"
icons="$tmp/PP.iconset"
mkdir -p "$app/Contents/MacOS" "$res" "$icons"
cp assets/PP.png "$res"
cp assets/languages.tsv "$res"
ditto resources "$res"
version=$(plutil -extract CFBundleShortVersionString raw Info.plist)
./scripts/release-notes.sh "v$version" > "$res/ReleaseNotes.md"
test -s dist/Engine/model.gguf || { echo "Run ./fetch-model.sh dist/Engine first" >&2; exit 1; }
ditto dist/Engine "$res/Engine"
cp assets/Rust-licenses.txt "$res/Engine/licenses/"
cp LICENSE "$res/Engine/licenses/PP-MIT.txt"
for size in 16 32 128 256 512; do
  sips -z "$size" "$size" assets/PP.png --out "$icons/icon_${size}x${size}.png" >/dev/null
  sips -z "$((2*size))" "$((2*size))" assets/PP.png --out "$icons/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$icons" -o "$res/PP.icns"
cp Info.plist "$app/Contents/"
MACOSX_DEPLOYMENT_TARGET=$(plutil -extract LSMinimumSystemVersion raw Info.plist)
export MACOSX_DEPLOYMENT_TARGET
target=aarch64-apple-darwin
cargo build --release --locked --offline --bin pp --target "$target" --target-dir "$tmp/rust"
install -m 755 "$tmp/rust/$target/release/pp" "$app/Contents/MacOS/PP"
if [[ -n "$identity" ]]; then
  signing=(--sign "$identity" --force)
  if [[ -n "$keychain" ]]; then
    signing+=(--keychain "$keychain")
  fi
  if [[ -n "$fingerprint" ]]; then
    signing+=(--timestamp=none)
    certificate="certificate leaf = H\"$fingerprint\""
  else
    signing+=(--timestamp --options runtime)
    certificate="anchor apple generic and certificate leaf[field.1.2.840.113635.100.6.1.13] exists and certificate leaf[subject.OU] = \"$team\""
  fi
  # The engine directory contains a command-line executable and its dylibs.
  test -x "$res/Engine/bin/llama-completion"
  for binary in "$res/Engine/bin/"*; do
    if [[ -f "$binary" && ! -L "$binary" ]]; then
      codesign "${signing[@]}" "$binary"
      codesign --verify --strict --test-requirement "=$certificate" "$binary"
    fi
  done
  codesign "${signing[@]}" --identifier local.lilt.mac "$app"
  codesign --verify --strict --test-requirement "=identifier \"local.lilt.mac\" and $certificate" "$app"
else
  codesign --sign - --identifier local.lilt.mac "$app"
fi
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
