# Changelog

**English** · [简体中文](docs/i18n/zh-Hans/CHANGELOG.md) · [繁體中文](docs/i18n/zh-Hant/CHANGELOG.md) · [Español](docs/i18n/es/CHANGELOG.md) · [Français](docs/i18n/fr/CHANGELOG.md) · [Português](docs/i18n/pt/CHANGELOG.md) · [Deutsch](docs/i18n/de/CHANGELOG.md) · [Русский](docs/i18n/ru/CHANGELOG.md) · [العربية](docs/i18n/ar/CHANGELOG.md) · [فارسی](docs/i18n/fa/CHANGELOG.md) · [Bahasa](docs/i18n/id/CHANGELOG.md) · [日本語](docs/i18n/ja/CHANGELOG.md) · [한국어](docs/i18n/ko/CHANGELOG.md)

## 0.1.4

### ✨ New features

- **Look up words offline.** PP includes eight dictionaries. Add or remove more in **Settings → Dictionaries**. PP translates the meanings it finds into your chosen language on your Mac.
- **See dictation as you speak.** A floating panel shows the transcript and, in translation mode, a translation preview. Set the optional **Insert and End Dictation** shortcut in Settings.
- **Update the translation model separately.** When a model update is available, open **About PP → Model** to download it. PP verifies the signed update information and the downloaded file, then uses the model for the next translation.

### 🛠 Improvements

- About PP shows the download size alongside the available app version.
- Uninstalling PP from Settings also removes downloaded models and dictionaries.

### 🩹 Bug fixes

- Translated dictation uses the final transcript when you finish, even if the preview is still catching up.

## 0.1.3

### ✨ New features

- PP checks that it can find the installed app and write to its folder before downloading an update.

### 🛠 Improvements

- Update errors now tell you whether PP couldn’t find the app, prepare the installation, verify the update, or replace the app, and what to try next.
- PP now ships with a fixed self-signed certificate. When updating a self-signed copy, PP checks that the update uses the same certificate.

### 🩹 Bug fixes

- When macOS runs PP from a temporary location, PP now checks the translation model in the installed app. If that model matches the release, PP can use the smaller update.

If you update from an ad hoc signed build, macOS may ask you to grant permissions again.

## 0.1.2

### ✨ New features

- Set separate global shortcuts for translating selected text and clipboard text in **Settings → General**. Both are optional.
- PP can download a smaller update when the translation model already on your Mac matches the new release. Versions through 0.1.1 still download the full ZIP.

### 🛠 Improvements

- Settings now groups controls under General, Translation, Dictation, Permissions and Updates. Choose a fixed target or use language rules on the Translation page.
- Read the documentation and release notes in any of the 13 interface languages.
- Release builds can use a stable Developer ID identity to help macOS recognize subsequent updates. Switching from an ad hoc build may require granting access again.
- The cat menu keeps common actions at the top level. Open Settings to change preferences.

### 🩹 Bug fixes

- In-app updates replace PP at its installed path and remove the previous app after a successful handoff.
- F5 now recognizes multiline editors that allow replacing text through their value and selection. When an editor cannot accept text directly, use **Copy Uninserted Text** in the cat menu.
- F5 can now find the editor through the active app when macOS fails to report focus. Fixed dictation in plain WebKit text areas.

## 0.1.1

### ✨ New features

- **Translate a selection.** Select text and use the cat menu, a shortcut you choose or **Services → Translate with PP** in a supported app. Your clipboard stays intact.
- **Keep several translations open.** Pin cards side by side, drag them into place and close them together from the cat menu.
- **Choose language pairs.** Automatic mode translates Chinese into English and other languages into Chinese. Customize the default and add exceptions in Settings.
- **Choose your appearance.** Follow your Mac or switch all PP windows to light or dark in Settings.
- **Choose from 13 interface languages.** New translations include Portuguese, German, Russian, Arabic, Persian, Bahasa, Japanese and Korean. Arabic and Persian use right-to-left layouts.
- **Manage updates.** About PP shows the installed version, release notes and update progress. Settings lets you change the daily check schedule or turn it off. Optional automatic downloads still require confirmation to install.

### 🛠 Improvements

- The menu bar cat now shows the dictation mode with whiskers and smiles while recording.
- The menu keeps translation commands close at hand. Settings groups language rules, the selection shortcut, login and updates.
- Long originals stay above the translation. Expand the two-line preview to read the whole passage.

### 🩹 Bug fixes

- Repeated launches share one main instance.
- Dictionary definitions keep their size while the local translation arrives.
- Look Up reconnects when a newly launched app initially rejects notifications, waits for a dictionary that loads slowly and avoids translating a whole selection as a word.
- Starting another lookup or dictating no longer discards a pinned result.

## 0.1.0

**First public release** · Apple silicon · macOS 27 or later · No account required

[**Download PP for Mac ↓**](https://github.com/Sigma711/pp/releases/download/v0.1.0/PP-0.1.0-macOS-arm64.dmg) · [Installation guide](https://github.com/Sigma711/pp#install-in-three-steps)

Open the DMG, drag **PP** into **Applications** and open PP there. Look for the cat in the menu bar. The app includes its translation model. This build is ad hoc signed and has not been notarized by Apple.

### ✨ New features

- **Translate on demand.** Use Look Up or translate a copied passage into one of 102 language and script options.
- **Pin a result.** Keep a translation visible while you switch apps. Hover over long passages to reveal a draggable scrollbar.
- **Dictate with F5.** Press once to start and again to insert the transcript. You can translate it before insertion.
- **Choose your interface.** English, Simplified Chinese, Traditional Chinese, Spanish and French are available.
- **Update from the cat menu.** Check for a new version, review its notes and choose when to download and restart.

### 🛠 Improvements

- **Easier reading.** Numbered dictionary senses now start on separate lines, with pronunciations grouped with their translations.
- **Longer passages.** Each section can use a short extract of earlier translations. Turn this off for independent sections.
- **Easier setup.** Jump to Accessibility settings from the menu. PP reconnects when you approve within two minutes.
- **Lower idle memory.** The translation worker exits after each section.

### 🩹 Bug fixes

These fixes address issues found during development before the first public release.

- Closing a result cancels pending work so an older translation cannot reopen the card.
- A changed text selection blocks insertion. Recover the uninserted text from the menu.
- Keyboard mapping locks are released even when a concurrent process temporarily holds a duplicate descriptor.
- Rebuilding over an older app no longer leaves stale files that invalidate the signature.
