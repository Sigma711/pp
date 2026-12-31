# Changelog

## 0.1.0

PP is a Rust menu bar app for Apple silicon Macs running macOS 27 or later. Cargo builds the executable. Swift provides native views and macOS service adapters.

- Translate from supported Look Up popovers or explicitly translate the clipboard.
- Process long documents locally with optional within-document context.
- Dictate with F5, insert the transcript by default or choose a translation target.
- Choose English, Simplified Chinese, Traditional Chinese, Spanish or French independently of dictation and translation.
- Open Accessibility settings from the menu and reconnect automatically after approval within two minutes.
- Manage launch at login, optional microphone-key mapping and removal from the menu bar.

### Distribution

The ZIP includes PP.app, the Hy-MT3-1.8B Q4_K_M model, llama.cpp and license notices. Verify the download against SHA256SUMS. The app is ad hoc signed and not notarized. Use `oras pull ghcr.io/sigma711/pp:v0.1.0` to retrieve the ZIP and checksum from GitHub Packages with registry access.

### Known limitations

Look Up depends on host accessibility support. Native lookup may contact Apple before PP receives a result. Speech availability varies by device and locale. System approval may be required for Accessibility, microphone, speech recognition, keyboard mapping and launch at login.
