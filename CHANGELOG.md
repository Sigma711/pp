# Changelog

## 0.1.0

First public build for Apple silicon Macs running macOS 27 or later.

- Translate from supported Look Up popovers or explicitly translate the clipboard.
- Process long documents locally with optional within-document context.
- Dictate with F5, insert the transcript by default or choose a translation target.
- Choose English, Simplified Chinese, Traditional Chinese, Spanish or French independently of dictation and translation.
- Manage launch at login, optional microphone-key mapping and removal from the menu bar.

### Distribution

The ZIP includes PP.app, the Hy-MT3-1.8B Q4_K_M model, llama.cpp and license notices. Verify the download against SHA256SUMS. The app is ad hoc signed and not notarized. The OCI package contains downloadable files, not a runnable container.

### Known limitations

Look Up depends on host accessibility support. Native lookup may contact Apple before PP receives a result. Speech availability varies by device and locale. System approval may be required for Accessibility, microphone, speech recognition, keyboard mapping and launch at login.
