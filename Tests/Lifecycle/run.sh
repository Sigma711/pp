#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/../.."

scratch=$(mktemp -d "${TMPDIR:-/tmp}/pp-lifecycle.XXXXXXXX")
trap 'rm -r -- "$scratch"' EXIT

xcrun swiftc -swift-version 5 -module-cache-path "$scratch/modules" \
    Mac/I18n.swift Mac/Lifecycle.swift Mac/MicMapping.swift Tests/Lifecycle/*.swift \
    -o "$scratch/lifecycle-tests"
"$scratch/lifecycle-tests" "$scratch"
