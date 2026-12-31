#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
scratch=$(mktemp -d "${TMPDIR:-/tmp}/pp-tests.XXXXXXXX")
trap 'rm -r -- "$scratch"' EXIT
export CARGO_TARGET_DIR="$scratch/target"
MACOSX_DEPLOYMENT_TARGET=$(plutil -extract LSMinimumSystemVersion raw Info.plist)
export MACOSX_DEPLOYMENT_TARGET
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
plutil -lint Info.plist
./scripts/release-notes.sh "v$(plutil -extract CFBundleShortVersionString raw Info.plist)" > "$scratch/notes.md"
bash tests/ui/run.sh
app="$scratch/LocaleTests.app/Contents"
mkdir -p "$app/MacOS"
ditto resources "$app/Resources"
cp Info.plist "$app/"
xcrun swiftc macos/I18n.swift tests/i18n/main.swift -o "$app/MacOS/PP"
"$app/MacOS/PP"
