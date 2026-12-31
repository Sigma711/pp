<img src="assets/PP.png" width="88" alt="Silver tabby PP">

# PP

[![CI](https://github.com/Sigma711/pp/actions/workflows/ci.yml/badge.svg)](https://github.com/Sigma711/pp/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

PP is a Rust menu bar app for Apple silicon Macs. Invoke Look Up to translate a word or passage. Press F5 to dictate into the focused text field. PP inserts the transcript by default and can translate it before insertion. Choose **Interface Language** to switch between English, Simplified Chinese, Traditional Chinese, Spanish and French. The default follows macOS. This setting is independent of the speech locale and translation target.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/lookup-dark.png">
  <img src="docs/lookup.png" width="360" alt="PP showing a dictionary definition">
</picture>

## Install

Download the Apple silicon ZIP and SHA256SUMS from [Releases](https://github.com/Sigma711/pp/releases). Run `shasum -a 256 -c SHA256SUMS` in the download directory before extracting the archive. The build is ad hoc signed and has not been notarized by Apple. macOS may require explicit approval. You can also build directly from source.

The [GitHub Packages artifact](https://github.com/Sigma711/pp/pkgs/container/pp) carries the same ZIP and checksum as the release. With registry access and ORAS installed, run `oras pull ghcr.io/sigma711/pp:v0.1.0` in an empty directory and verify the checksum before extraction.

## Build and run

Use an Apple silicon Mac running macOS 27 or later. Install the macOS 27 SDK with Swift, current stable Rust with the aarch64-apple-darwin target, and Python 3.9 or later. Tests also require Clippy and rustfmt.

```sh
git clone https://github.com/Sigma711/pp.git
cd pp
make build
open dist/PP.app
```

The first build downloads a 1.35 GB quantized translation model and the arm64 runtime. The build verifies SHA-256 digests and produces an ad hoc signed app. Keep the app in a stable location before granting permissions or enabling launch at login.

## Use PP

- **Look Up** — Click the cat and choose **Allow Accessibility Access…** to open **System Settings → Privacy & Security → Accessibility**. Turn on PP. If it is missing, use **+** to select PP.app. PP checks for approval for two minutes and reconnects automatically. If you approve later, click the cat to retry. Invoke macOS Look Up in a supported app. Selecting text alone does nothing.
- **Dictation** — Choose **Allow Microphone & Speech Recognition…** to request access. If you previously denied a permission, choose the same command to open its privacy settings. Focus a text field and tap F5 to start and again to stop. The menu bar shows recording status. Cancel from the menu. Recording stops after 60 seconds.
- **Translation** — Choose a target under **Translate to**. Enable **Dictate and Translate to** to translate dictation. The translation menu lists 102 language and script options. The default translation target is Chinese and the default dictation locale is zh-CN. Speech recognition depends on local macOS language support.
- **Keyboard** — Some Macs route the microphone key to system dictation. The optional mapping changes Voice Command to F5 on connected keyboards until PP exits. PP records its own mapping for recovery after a crash. Avoid concurrent remapping tools.
- **Login and removal** — Toggle **Open at Login** and approve it in System Settings if requested. Choose **Uninstall PP** and confirm to unregister the login item, restore owned mappings, move the running app to Trash and clear preferences. Other builds and the source checkout remain intact.

## Privacy and limitations

PP starts a local llama.cpp process for each chunk that needs translation. The process exits after generating that chunk. The menu bar app does not keep the model loaded while idle. It passes input through a pipe and keeps no query history. Dictation requires on-device recognition. If writing fails, the last uninserted result stays in memory for manual copy or discard. PP writes to the clipboard only on explicit copy. Errors appear for three seconds without taking focus.

<img src="docs/report.png" width="320" alt="An insertion error with a recovery hint">

PP observes the native Look Up popover through Accessibility. macOS can display it briefly and may already have contacted Apple before PP takes over. If a host does not expose the expected controls, PP leaves the native interface alone. This is not a system-wide network block.

For long documents, copy the text and choose **Translate Clipboard**. PP only reads the clipboard when you choose this command. It splits masked text into chunks of up to 1,200 UTF-8 bytes, preferring paragraph and sentence boundaries. By default the next chunk receives an extract of up to 48 characters from the first eligible translated sentence and up to 64 from the latest one. Disable **Use Previous Context in Long Texts** for independent chunks. Closing the card cancels remaining work. Each chunk has a 640-token output budget. Incomplete output and damaged placeholders are rejected. Sentences containing protected placeholders are skipped when extracting context. Check translations before using them for consequential tasks.

## Development

Cargo builds the executable from [src/main.rs](src/main.rs). Rust handles menu commands, Accessibility events, dictation state, translation, login and removal. The [Swift bridge](macos) renders native AppKit and SwiftUI views and exposes system services. The bundled llama.cpp worker runs inference on demand.

Run `make test` for isolated tests without the model, or `make verify` to build and run the bundled translation checks too. See [Contributing](CONTRIBUTING.md), [architecture and manual checks](docs/testing.md) and [security reporting](SECURITY.md).

PP is licensed under the [MIT License](LICENSE). See [third-party notices](THIRD_PARTY.md) for the model, runtime and library terms.
