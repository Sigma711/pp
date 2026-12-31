# Changelog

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
