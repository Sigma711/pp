# Architecture and verification

The Rust menu bar controller coordinates macOS Accessibility, Speech and Service Management on the main thread. Dictation captures the focused target before recording and checks it again before writing. The settings domain and mapping journal retain their pre-rename identifiers to preserve recovery across upgrades.

Cargo links native views and service adapters into the Rust executable. Swift sends command identifiers to Rust and reads menu and card data as JSON. The caller releases each owned C string from the UI bridge with `free`. A generation counter cancels stale requests. The worker serializes model processes, masks protected spans and checks the completion marker before restoring text.

## Automated checks

- `make test` runs Rust formatting, Clippy, worker and dictation tests, Swift type checking, F5 routing, lifecycle fixtures, locale resources and offscreen AppKit layout tests. It does not require a model or change login items.
- `make verify` adds a signed bundle build and three short translation samples plus a five-section document with context enabled and disabled. The self-test does not start the event tap or microphone.
- `make format` applies rustfmt and swift-format.

## Before a release

Use a disposable macOS account for stateful tests. Record the OS, keyboard type and application version.

| Action | Expected result |
| --- | --- |
| Start without permissions, select text, then press F5 | No permission dialog or dictation window. A short error is allowed. |
| Trigger Look Up in TextEdit and Safari via Force Click, three-finger tap and context menu | One PP result where supported. Unrelated popovers stay open. |
| Dictate, change the insertion point, then stop | No write to a changed target. Recover the result from the menu. |
| Test Fn, Shift+F5 and a held F5 | No unexpected toggle or repeated recording. |
| Enable login, sign out and sign back in | One menu item and no main window. |
| Toggle optional mapping and quit, then repeat with uninstall | Existing mappings survive. Only the running bundle goes to Trash. |
| Change display scale and appearance and test each screen edge | Controls remain accessible. Long content scrolls without moving the header. |
