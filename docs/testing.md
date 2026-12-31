# Architecture and verification

The Rust menu bar controller coordinates macOS Accessibility, Speech and Service Management on the main thread. Dictation captures the focused target before recording and checks it again before writing. The bundle and settings domain use `local.lilt.mac`. The keyboard mapping journal stays under `~/Library/Application Support/Lilt/` so an upgrade can restore a previous mapping.

Cargo links native views and service adapters into the Rust executable. Swift sends command identifiers to Rust and reads menu and card data as JSON. The caller releases each owned C string from the UI bridge with `free`. A generation counter cancels stale requests. The worker serializes model processes, masks protected spans and checks the completion marker before restoring text.

## Automated checks

- `make test` runs Rust formatting, Clippy, worker and dictation tests, Swift type checking, F5 routing, lifecycle fixtures, locale resources and offscreen AppKit layout tests. It does not require a model or change login items.
- `make verify` adds an ad hoc signed bundle build, menu decoding checks for all five interface languages and three short translation samples plus a five-section document with context enabled and disabled. The self-test does not start the event tap or microphone.
- `make format` applies rustfmt and swift-format.

## Distribution

Run `./package.sh` after `make verify`. It verifies the signature, archives the app and checks both the ZIP and its SHA-256 digest in `dist/release/`. The [release workflow](../.github/workflows/release.yml) runs manually on main. It checks that the annotated version tag points to the checked-out commit, runs verification and packages once. It pushes the files to GHCR, compares the registry manifest with the archive digest and attaches the same files to GitHub Releases.

## Before a release

Use a disposable macOS account for stateful tests. Record the OS, keyboard type and application version.

| Action | Expected result |
| --- | --- |
| Start without permissions, select text, then press F5 | No permission dialog or dictation window. A short error is allowed. |
| Choose Allow Accessibility Access and enable PP within two minutes | Settings opens on Accessibility. F5 and Look Up reconnect without reopening the menu. |
| Deny microphone or speech access | No automatic settings redirect. Choose the permission command again to open the blocked privacy pane. |
| Trigger Look Up in TextEdit and Safari via Force Click, three-finger tap and context menu | One PP result where supported. Unrelated popovers stay open. |
| Dictate, change the insertion point, then stop | No write to a changed target. Recover the result from the menu. |
| Test Fn, Shift+F5 and a held F5 | No unexpected toggle or repeated recording. |
| Enable login, sign out and sign back in | One menu item and no main window. |
| Toggle optional mapping and quit, then repeat with uninstall | Existing mappings survive. Only the running bundle goes to Trash. |
| Change display scale and appearance and test each screen edge | Controls remain accessible. Long content scrolls without moving the header. |
