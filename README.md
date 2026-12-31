<img src="Assets/PP.png" width="88" alt="Silver tabby PP">

# PP

[![CI](https://github.com/Sigma711/pp/actions/workflows/ci.yml/badge.svg)](https://github.com/Sigma711/pp/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[简体中文](docs/zh-CN.md)

PP is a menu bar app for Apple silicon Macs. Invoke Look Up to translate a word or passage. Press F5 to dictate into the focused text field. PP inserts the transcript by default and can translate it before insertion. The menus are in Simplified Chinese.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/lookup-dark.png">
  <img src="docs/lookup.png" width="360" alt="PP translating a database instruction into Chinese">
</picture>

## Build and run

Use macOS 27 or later, Apple silicon, the macOS 27 SDK, a current stable Rust toolchain with Rust 2024 support, and Python 3.9 or later.

```sh
git clone https://github.com/Sigma711/pp.git
cd pp
make build
open dist/PP.app
```

The first build downloads a 1.35 GB quantized translation model and the arm64 runtime. The build verifies SHA-256 digests and produces an ad hoc signed app. Keep the app in a stable location before granting permissions or enabling launch at login.

## Use PP

- **Look Up** — Click the cat in the menu bar, choose **允许辅助功能**, grant Accessibility access and reopen the menu. Invoke macOS Look Up in a supported app. Selecting text alone does nothing.
- **Dictation** — Choose **授权麦克风和语音识别…** to request access. Focus a text field and tap F5 to start and again to stop. The menu bar shows recording status. Cancel from the menu. Recording stops after 60 seconds.
- **Translation** — Choose a target under **译为**. Enable **听写后译为** to translate dictation. The translation menu lists 102 language and script options. Speech recognition depends on local macOS language support.
- **Keyboard** — Some Macs route the microphone key to system dictation. The optional mapping changes Voice Command to F5 on connected keyboards until PP exits. PP records its own mapping for recovery after a crash. Avoid concurrent remapping tools.
- **Login and removal** — Toggle **登录时自动启动** and approve it in System Settings if requested. Choose **卸载 PP** and confirm to unregister the login item, restore owned mappings, move the running app to Trash and clear preferences. Other builds and the source checkout remain intact.

## Privacy and limitations

PP runs a fresh local Hy-MT3 process for each translation. It passes input through a pipe and keeps no query history. Dictation requires on-device recognition. If writing fails, the last uninserted result stays in memory for manual copy or discard. The clipboard changes only on explicit copy.

PP observes the native Look Up popover through Accessibility. macOS can display it briefly and may already have contacted Apple before PP takes over. If a host does not expose the expected controls, PP leaves the native interface alone. This is not a system-wide network block.

The translation limit is 4,096 UTF-8 bytes in and 640 generated tokens out. Incomplete output and damaged placeholders are rejected. Check translations before using them for consequential tasks.

## Development

Run `make test` for isolated tests without the model, or `make verify` to build and run the bundled translation checks too. See [Contributing](CONTRIBUTING.md), [architecture and manual checks](docs/testing.md) and [security reporting](SECURITY.md).

PP is licensed under the [MIT License](LICENSE). See [third-party notices](THIRD_PARTY.md) for the model, runtime and library terms.
