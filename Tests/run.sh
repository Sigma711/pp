#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
scratch=$(mktemp -d "${TMPDIR:-/tmp}/pp-tests.XXXXXXXX")
trap 'rm -r -- "$scratch"' EXIT
export CARGO_TARGET_DIR="$scratch/target"
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
plutil -lint Info.plist
xcrun swiftc -swift-version 5 -warnings-as-errors -import-objc-header Mac/PPCore.h -typecheck Mac/*.swift
xcrun swiftc Mac/DictationKey.swift Tests/Input/main.swift -o "$scratch/input"
"$scratch/input"
bash Tests/Lifecycle/run.sh
bash Tests/UI/run.sh
app="$scratch/LocaleTests.app/Contents"
mkdir -p "$app/MacOS"
ditto Resources "$app/Resources"
cp Info.plist "$app/"
xcrun swiftc Mac/I18n.swift Tests/I18n/main.swift -o "$app/MacOS/PP"
"$app/MacOS/PP"
