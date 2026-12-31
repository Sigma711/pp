#!/bin/bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
build_dir="$(mktemp -d "${TMPDIR:-/tmp}/pp-ui-tests.XXXXXXXX")"
trap 'rm -rf -- "$build_dir"' EXIT

xcrun swiftc -swift-version 5 -module-cache-path "$build_dir/modules" \
    "$repo_root/macos/I18n.swift" "$repo_root/macos/Panel.swift" "$repo_root/tests/ui/main.swift" \
    -o "$build_dir/pp-ui-tests"
"$build_dir/pp-ui-tests"
