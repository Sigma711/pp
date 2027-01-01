# Architecture and verification

**English** · [简体中文](i18n/zh-Hans/testing.md) · [繁體中文](i18n/zh-Hant/testing.md) · [Español](i18n/es/testing.md) · [Français](i18n/fr/testing.md) · [Português](i18n/pt/testing.md) · [Deutsch](i18n/de/testing.md) · [Русский](i18n/ru/testing.md) · [العربية](i18n/ar/testing.md) · [فارسی](i18n/fa/testing.md) · [Bahasa](i18n/id/testing.md) · [日本語](i18n/ja/testing.md) · [한국어](i18n/ko/testing.md)

The Rust menu bar controller coordinates macOS Accessibility, Speech and Service Management on the main thread. Dictation captures the focused target before recording and checks it again before writing. The bundle and settings domain use `local.lilt.mac`. The keyboard mapping journal stays under `~/Library/Application Support/Lilt/` so an upgrade can restore a previous mapping.

Cargo links native views and service adapters into the Rust executable. Swift sends command identifiers to Rust and reads menu and card data as JSON. The caller releases each owned C string from the UI bridge with `free`. A per-card queue cancels dismissed jobs independently of the dictation generation counter. A directory lock is acquired before the main app sets up menu items, the global shortcut or input hooks. The worker serializes model processes, masks protected spans and checks the completion marker before restoring text.

## Build and run

Use an Apple silicon Mac running macOS 27 or later. Install the macOS 27 SDK with Swift, current stable Rust with the aarch64-apple-darwin target, and Python 3.9 or later. Tests also require Clippy and rustfmt.

```sh
git clone https://github.com/Sigma711/pp.git
cd pp
make build
open dist/PP.app
```

The first build downloads a 1.35 GB quantized translation model and the arm64 runtime. The build verifies SHA-256 digests and produces an ad hoc signed app by default. Keep the app in a stable location before granting permissions or enabling launch at login.

## Translation limits

PP masks detected URLs, email addresses and code spans. It splits the result at natural boundaries within 1,200 UTF-8 bytes per section. Context includes up to 48 characters from the first eligible translated sentence and up to 64 from the latest one. Sentences containing protected placeholders are skipped. Each section has a 640-token generation budget. Incomplete output and damaged placeholders fail the request.

## Automated checks

- `make test` runs Rust formatting, Clippy, worker and dictation tests, Swift type checking, F5 routing, lifecycle fixtures, locale resources and offscreen AppKit layout tests. It does not require a model or change login items.
- `make smoke` adds a signed bundle build, menu decoding checks for all supported interface languages and three short translation samples.
- `make verify` also translates a five-section document with context enabled and disabled. The self-test does not start the event tap or microphone.
- `python3 scripts/check-docs.py` checks the guide versions, localized labels, repository links and release sections against the app. Read the changes in context as well. A matching label cannot prove that the instructions still work.
- `make format` applies rustfmt and swift-format.

## Distribution

Run `./package.sh` after `make verify`. It verifies the signature, mounts the DMG read-only, tests both full and model-free ZIP upgrades in temporary directories and checks all three SHA-256 digests in `dist/release/`. The installer preserves quarantine and swaps the app at its existing path. If arming the restart fails, the installer rolls back the swap. A successful handoff clears the temporary installation directory.

The delta filename includes the SHA-256 of the model omitted from the archive. PP checks the installed model only when a newer release offers a delta. If there is no match, PP selects the full ZIP. After extraction, PP copies the local model into the staged bundle and verifies the complete signature before swapping directories. Test a changed or missing model as well as a matching one.

After publication, with registry access, run `oras pull ghcr.io/sigma711/pp:v$(plutil -extract CFBundleShortVersionString raw Info.plist)` to retrieve the release assets and SHA256SUMS from GitHub Packages. Run `shasum -a 256 -c SHA256SUMS` in the download directory containing all the assets.

For each release, update the guide version and release examples in every language. Add a version heading to [the changelog](../CHANGELOG.md) and its translations and list only that version’s New features, Improvements and Bug fixes. Use an explicit empty entry when a category has no changes. Run `./scripts/release-notes.sh v0.1.4` with the intended tag to preview the exact notes. The [release workflow](../.github/workflows/release.yml) runs manually on main. Run `make verify` on a physical Apple silicon Mac first. Enter the tested commit from `git rev-parse HEAD` as `verified_commit`. The tested commit must match the tag. Only workflow changes may follow it on main. It repeats `make smoke` and packages once. Hosted runners can exceed the 90-second limit per section during long translations. It pushes the files to GHCR, compares the registry manifest with the archive digest and attaches the same files to GitHub Releases.

### Self-signed releases

Configure one signing method for the release workflow. For self-signed releases, set the public repository Actions variable `PP_SELF_SIGNED_SHA1` to the fixed certificate’s 40-character SHA-1 fingerprint. Set the Actions secrets `PP_SELF_SIGNED_P12_BASE64` and `PP_SELF_SIGNED_P12_PASSWORD` to the Base64-encoded password-protected PKCS#12 identity and its password. Leave the Developer ID signing settings empty. The workflow imports the identity into a temporary keychain. Missing signing settings or a fingerprint mismatch stop the release.

For a local signed build, set `PP_SELF_SIGNED_SHA1` and use the matching identity from your login keychain. Keep the same certificate and bundle identifier `local.lilt.mac` across releases. Test that in-app updates from a self-signed build accept the same certificate and reject a different one. Apple doesn’t trust the self-signed certificate and hasn’t notarized the app. When migrating from an ad hoc build, check whether macOS asks you to grant permissions again.

### Developer ID signing

Set the repository Actions variable `PP_APPLE_TEAM_ID` to the 10-character Apple Developer Team ID. Add the Actions secrets `PP_DEVELOPER_ID_P12_BASE64` and `PP_DEVELOPER_ID_P12_PASSWORD` with the Base64-encoded password-protected Developer ID Application identity and its password. Include the certificate chain in the export. The release workflow imports the identity into a temporary keychain on a GitHub-hosted runner and deletes the keychain after packaging. Keep the Team ID configured when rotating certificates so missing or invalid credentials stop the release.

Local development builds are signed ad hoc by default. To test a signed build with an existing identity, set `PP_CODESIGN_IDENTITY` and `PP_APPLE_TEAM_ID` before running `make verify`. You can also set `PP_CODESIGN_KEYCHAIN` to use an existing nondefault keychain. Verify the team, bundle identifier and designated requirement with `codesign -dv --verbose=4 dist/PP.app` and `codesign -dr - dist/PP.app`.

Keep the same Team ID and bundle identifier `local.lilt.mac` across releases. The first upgrade from an ad hoc build can require permissions to be granted again. Developer ID signing establishes the app identity. Apple notarization is a separate release step.

## Before a release

Use a disposable macOS account for stateful tests. Record the OS, keyboard type and application version.

| Action | Expected result |
| --- | --- |
| Start without permissions, select text, then press F5 | No permission dialog or dictation window. A short error is allowed. |
| Choose Allow Accessibility Access and enable PP within two minutes | Settings opens on Accessibility. F5 and Look Up reconnect without reopening the menu. |
| Deny microphone or speech access | No automatic settings redirect. Choose the permission command again to open the blocked privacy pane. |
| Trigger Look Up in TextEdit and Safari via Force Click, three-finger tap and context menu | One PP result where supported. Unrelated popovers stay open. |
| Press F5 twice in a plain multiline editor with a selected word | The transcript replaces the selection. The surrounding lines and clipboard stay intact. |
| Dictate in an editor without a direct write interface | Retrieve the transcript with Copy Uninserted Text. No floating control appears. |
| Press F5 in a password field or with secure input enabled | No recording or insertion. |
| Dictate, change the insertion point, then stop | No write to a changed target. Recover the result from the menu. |
| Test Fn, Shift+F5 and a held F5 | No unexpected toggle or repeated recording. |
| Enable login, sign out and sign back in | One menu item and no main window. |
| Toggle optional mapping and quit, then repeat with uninstall | Existing mappings survive. Only the running bundle goes to Trash. |
| Change display scale and appearance and test each screen edge | Controls remain accessible. Long content scrolls without moving the header. |
| Reopen PP from Finder and race a second launch | One menu item and one main process. Quit and verify a subsequent launch works. |
| Select two paragraphs in TextEdit, use Services and then the custom shortcut | The full selection translates. The previous clipboard value is unchanged. |
| Pin a pending result, translate again and choose Close All Translations | Both cards close and late results stay hidden. |
| Turn automatic checks off, then on | The frequency picker hides, then returns. Downloading and restarting remain separate decisions. |
| Test both dictation modes before, during and after recording | Original dictation keeps short whiskers and translated dictation keeps long whiskers. Only the mouth changes when recording starts or stops. |

### Look Up and appearance regression checks

- Start PP first. Launch TextEdit with a fresh document containing `resilience`. Invoke macOS Look Up over that word without reopening the cat menu. Repeat in Safari. Expect exactly one card per request, a small definition and a completed translation. Repeat immediately after switching apps to exercise delayed Accessibility registration.
- Select several paragraphs without invoking Look Up. No result should appear until you request a translation. The selection command, Services and a custom shortcut must not change the general pasteboard.
- With a card pinned, switch between Light, Dark and Follow System. Verify open windows update immediately. Check the mirrored layout in Arabic and Persian, and verify the interface menu has a single Bahasa entry.
