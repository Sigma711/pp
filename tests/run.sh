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
python3 scripts/check-docs.py
python3 tests/test_pack_dictionaries.py
python3 tests/test_dictionary_bundle.py
./scripts/release-notes.sh "v$(plutil -extract CFBundleShortVersionString raw Info.plist)" > "$scratch/notes.md"
xcrun swiftc macos/I18n.swift macos/Shortcut.swift tests/shortcuts/main.swift -o "$scratch/shortcuts"
"$scratch/shortcuts"
bash tests/ui/run.sh
app="$scratch/LocaleTests.app/Contents"
mkdir -p "$app/MacOS"
ditto resources "$app/Resources"
cp Info.plist "$app/"
xcrun swiftc macos/I18n.swift tests/i18n/main.swift -o "$app/MacOS/PP"
"$app/MacOS/PP"
