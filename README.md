<img src="assets/PP.png" width="82" alt="PP, a silver tabby">

# PP · v0.1.4

**English** · [简体中文](docs/i18n/zh-Hans/README.md) · [繁體中文](docs/i18n/zh-Hant/README.md) · [Español](docs/i18n/es/README.md) · [Français](docs/i18n/fr/README.md) · [Português](docs/i18n/pt/README.md) · [Deutsch](docs/i18n/de/README.md) · [Русский](docs/i18n/ru/README.md) · [العربية](docs/i18n/ar/README.md) · [فارسی](docs/i18n/fa/README.md) · [Bahasa](docs/i18n/id/README.md) · [日本語](docs/i18n/ja/README.md) · [한국어](docs/i18n/ko/README.md)

**Translate a passage. Dictate into the app you already use.** PP lives in your Mac’s menu bar. Translation and dictation run on your device. No account or API key is required.

[**Download PP for Mac ↓**](https://github.com/Sigma711/pp/releases/latest) · [What’s new](CHANGELOG.md) · [Troubleshooting](#if-something-goes-wrong)

Apple silicon • macOS 27 or later • About 1.4 GB, including the translation model

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/lookup-dark.png">
  <img src="docs/lookup.png" width="360" alt="PP showing a dictionary definition">
</picture>

## Install in three steps

Check **Apple menu → About This Mac**. You need an Apple M-series chip and macOS 27 or later.

1. **Download** the file ending in **.dmg** from [Releases](https://github.com/Sigma711/pp/releases/latest). You only need that one file.
2. **Open the DMG** in Downloads. Drag **PP** onto the **Applications** folder in the same window. Eject the PP disk in Finder.
3. **Open Applications → PP**. Look for a small cat at the top of your screen, near the clock. No main window opens.

PP releases use a self-signed certificate that Apple doesn’t trust, and Apple hasn’t notarized the app. If macOS blocks it, see [Apple’s guide to opening apps](https://support.apple.com/en-us/102445). Only approve software you trust. You do not need to disable system protections.

## Try your first translation

Select **Good morning** in TextEdit. Right-click and choose **Services → Translate with PP**. If your app hides Services, try its application menu. For text you already copied, choose **Translate Clipboard** from the cat menu.

**Translate a selection.** Click the cat and choose **Translate Selected Text**. Approve Accessibility access if needed, then return to the text and try again. The selection command never simulates Copy or falls back to an old clipboard item.

**Choose shortcuts.** Open **Settings → General** and click **Record Shortcut…** next to **Translate Selected Text** or **Translate Clipboard**. Each starts unassigned. Pick a different combination for each action. If a shortcut is unavailable, the previous binding stays active. Use the × beside a shortcut to clear it.

**Choose the language.** Open **Settings → Translation**. With **Use Language Rules**, Chinese translates to English and other languages translate to Chinese by default. Change the default or add a rule for a specific source language. To send every translation to the same language, pick it under **Target Language**. Detection runs on your Mac and can be ambiguous for short words or mixed languages.

**Keep several results.** Pin a translation, drag its header to one side and translate another passage. Click outside to dismiss only the temporary result. Use **×** on a pinned card or choose **Close All Translations** from the cat menu. Long originals start collapsed above the translation. Hover to reveal a scrollbar when the result overflows.

**Personalize PP.** In **Settings → General**, follow your Mac’s appearance or choose Light or Dark. Open cards update immediately. **Interface Language** offers English, Simplified or Traditional Chinese, Spanish, French, Portuguese, German, Russian, Arabic, Persian, Bahasa, Japanese and Korean.

## Look up a word or dictate

| I want to… | What to do |
| --- | --- |
| Translate a word without copying | Open **Settings → Permissions → Allow Accessibility Access…**. In the settings page that opens, turn on **PP**. If missing, click **+** and choose PP from Applications. PP checks for approval for two minutes. After that, click the cat to reconnect. |
| Look up a word | In a supported app, Control-click a word and choose **Look Up**, or use the trackpad gesture you use for Look Up. Selecting text on its own does nothing. |
| Type by speaking | Enable Accessibility as above. Under **Permissions**, choose **Allow Microphone & Speech Recognition…** and approve both requests. Under **Dictation**, pick **Dictation Language** to match what you speak. Click a text field and tap **F5** to begin. Tap **F5** again to insert the transcript. |
| Speak one language and type another | Pick a target or rule in **Settings → Translation**. Turn on **Translate Dictation** in **Settings → Dictation**. Turn it off to type the original words. |
| Translate a long document | Select the passage and choose **Translate Selected Text**. PP translates it in sections. Leave **Use Previous Context in Long Texts** on for continuity. Turn it off for unrelated passages. Closing the card cancels remaining work. |

The floating panel stays open when you click elsewhere. Watch the transcript change as PP recognizes your speech. In translation mode the translation follows below. Click **×**, press **F5**, or use the optional **Insert and End Dictation** shortcut to insert the final result. If focus has moved, copy the result from the PP menu. Choose **Cancel Dictation** to discard it.

Short whiskers mean original dictation. Long whiskers mean translated dictation. In both modes, the cat smiles only while recording.

## If something goes wrong

- **Only the macOS dictionary appears.** Check PP under **System Settings → Privacy & Security → Accessibility**. Open the cat menu to reconnect. Some apps do not expose their Look Up popover. Try the selection command or Services instead.

- **No window appeared.** Look for the cat in the menu bar. Click it to see the commands.
- **F5 starts Apple Dictation.** In **Settings → Dictation**, choose **Remap Microphone Key to F5…** and confirm. PP restores its mapping when you quit. Avoid other remapping tools while this is enabled.
- **The microphone is blocked.** Choose the permission command again to open the relevant privacy settings. Check that on-device recognition is available for your language. The default is Mandarin Chinese (China).
- **My words were not inserted.** Click the cat and choose **Copy Uninserted Text**. PP keeps the result for you to copy if an editor does not support direct insertion or if you move focus. A recording ends automatically after 60 seconds.

<img src="docs/report.png" width="320" alt="A short error message with a recovery hint">

## Updates, startup and removal

- **Update** · Open **About PP** to see the version, release notes and update status. PP checks daily by default. Under **Settings → Updates**, choose hourly, daily or weekly, or turn off automatic checks to hide the frequency picker. Automatic downloads are off by default. When a download is verified, choose whether to install and restart or wait. A deferred download is cleared when you quit. PP reuses the installed model when its checksum matches the update. Older versions through 0.1.1 still need a full download to get this updater. For a manual install, always use the DMG. In-app updates replace PP at its installed path. When the signing identity changes, macOS may ask you to grant access again.
- **Start with your Mac** · Turn on **Settings → General → Open at Login**. Approve PP in Login Items if prompted. This refers to signing in to your Mac. There is no PP account.
- **Uninstall** · Choose **Settings → General → Uninstall PP → Move to Trash and Clear Settings**. This removes the running copy and its model, clears preferences, disables launch at login and restores PP’s keyboard mapping. Other copies remain on disk.

## Model updates and word notes

Use **About PP → Model** to download a translation model update when one is available. PP checks for models on the app update schedule and downloads one when you ask. PP verifies the signed update information and the downloaded file before using the model for your next translation. If the download or verification fails, PP uses the previous model or the bundled one. The bundled model works offline. Uninstalling PP from Settings also removes downloaded models and dictionaries.

PP looks up a word in its source language. English entries come from Open English Wordnet 2026. Entries for other languages come from the English edition of Wiktionary via Kaikki and Wiktextract. PP’s local model translates the meanings it finds into your chosen target language. These translations can be imprecise. PP checks other installed dictionaries if necessary and skips the note when it finds no match.

PP includes dictionaries for Chinese, English, Spanish, French, Portuguese, Russian, Japanese and Korean. You can download or remove additional dictionaries in **Settings**. Installed dictionaries work offline and independently of the macOS dictionary. Coverage varies by language and script.

In supported apps, you can still trigger a lookup from macOS **Look Up**. If you only see the system dictionary, try **Translate Selected Text**.

## What stays on your Mac

PP reads the clipboard only when you choose the clipboard command. It keeps no translation history. The last uninserted result stays in memory until copied, discarded, replaced or the app exits. The model exits after each section. macOS Look Up may briefly appear and may contact Apple before PP receives a result. Choose **Translate Clipboard** to avoid the system Look Up step.

Update checks and downloads contact GitHub. Turn off automatic checks and downloads for manual updates only. They do not include your translations, voice recordings or clipboard text.

## For developers

[Build and test](docs/testing.md) · [Contribute](CONTRIBUTING.md) · [Report a security issue](SECURITY.md) · [MIT license](LICENSE) · [Third-party notices](THIRD_PARTY.md)

[![CI](https://github.com/Sigma711/pp/actions/workflows/ci.yml/badge.svg)](https://github.com/Sigma711/pp/actions/workflows/ci.yml)
