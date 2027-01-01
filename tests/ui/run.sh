#!/bin/bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
build_dir="$(mktemp -d "${TMPDIR:-/tmp}/pp-ui-tests.XXXXXXXX")"
mv "$build_dir" "$build_dir.noindex"
build_dir="$build_dir.noindex"
trap 'rm -r -- "$build_dir"' EXIT

app="$build_dir/PPUITests.app/Contents"
mkdir -p "$app/MacOS"
ditto "$repo_root/resources" "$app/Resources"
cp "$repo_root/assets/PP.png" "$app/Resources/"
cat > "$app/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "https://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleExecutable</key><string>PPUITests</string>
    <key>CFBundleIdentifier</key><string>local.lilt.ui-tests</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>LSUIElement</key><true/>
</dict>
</plist>
PLIST
xcrun swiftc -swift-version 5 -whole-module-optimization -module-cache-path "$build_dir/modules" \
    "$repo_root/macos/I18n.swift" "$repo_root/macos/Panel.swift" "$repo_root/macos/DictationPanel.swift" \
    "$repo_root/macos/About.swift" "$repo_root/macos/Preferences.swift" "$repo_root/tests/ui/main.swift" \
    -o "$app/MacOS/PPUITests"
if [[ $# -eq 1 ]]; then
    for appearance in light dark; do
        "$app/MacOS/PPUITests" -interfaceLanguage zh-Hans -appAppearance "$appearance" --screenshots "$1"
    done
fi
for localization in "$app/Resources/"*.lproj; do
    language="${localization##*/}"
    language="${language%.lproj}"
    "$app/MacOS/PPUITests" -interfaceLanguage "$language"
done
