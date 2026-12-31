<img src="assets/PP.png" width="82" alt="PP, a silver tabby">

# PP

**Translate a passage. Dictate into the app you already use.** PP lives in your Mac’s menu bar. Translation and dictation run on your device. No account or API key is required.

[**Download PP for Mac ↓**](https://github.com/Sigma711/pp/releases/download/v0.1.0/PP-0.1.0-macOS-arm64.dmg) · [What’s new](https://github.com/Sigma711/pp/releases/latest) · [Troubleshooting](#if-something-goes-wrong)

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

The first release is ad hoc signed and has not been notarized by Apple. If macOS blocks it, see [Apple’s guide to opening apps](https://support.apple.com/en-us/102445). Only approve software you trust. You do not need to disable system protections.

## Try your first translation

Copy **Good morning**. Click the cat, choose **Translate to** and select a language. Click the cat again and choose **Translate Clipboard**. The translation appears near your pointer. Click the copy icon to copy it. Click outside the card to dismiss it.

**Keep a translation in sight** · Click the pin to keep the card above other apps while you read. Click **×** to close a pinned card or unpin it to restore click-away dismissal. Starting another lookup or dictation replaces the current card. For long passages, move the pointer over the card to reveal the scrollbar. Drag it or scroll with two fingers.

This works without enabling Accessibility or the microphone. The default target is Chinese. Choose **Interface Language** to change the menus independently. PP supports English, Simplified Chinese, Traditional Chinese, Spanish and French.

## Look up a word or dictate

| I want to… | What to do |
| --- | --- |
| Translate a word without copying | Choose **Allow Accessibility Access…**. In the settings page that opens, turn on **PP**. If missing, click **+** and choose PP from Applications. PP checks for approval for two minutes. After that, click the cat to reconnect. |
| Look up a word | In a supported app, Control-click a word and choose **Look Up**, or use the trackpad gesture you use for Look Up. Selecting text on its own does nothing. |
| Type by speaking | Enable Accessibility as above. Choose **Allow Microphone & Speech Recognition…** and approve both requests. Pick **Dictation Language** to match what you speak. Click a text field and tap **F5** to begin. Tap **F5** again to insert the transcript. |
| Speak one language and type another | Select the output under **Translate to**, then choose **Dictate and Translate to**. To switch back, choose **Dictate Without Translating**. |
| Translate a long document | Copy the passage and choose **Translate Clipboard**. PP translates it in sections. Leave **Use Previous Context in Long Texts** on for continuity. Turn it off for unrelated passages. Closing the card cancels remaining work. |

## If something goes wrong

- **No window appeared.** Look for the cat in the menu bar. Click it to see the commands.
- **F5 starts Apple Dictation.** In PP, choose **Remap Microphone Key to F5…** and confirm. PP restores its mapping when you quit. Avoid other remapping tools while this is enabled.
- **The microphone is blocked.** Choose the permission command again to open the relevant privacy settings. Check that on-device recognition is available for your language. The default is Mandarin Chinese (China).
- **My words were not inserted.** Click the cat and choose **Copy Uninserted Text**. PP avoids typing into a different field if you move focus. A recording ends automatically after 60 seconds.

<img src="docs/report.png" width="320" alt="A short error message with a recovery hint">

## Updates, startup and removal

- **Update** · Click **Check for Updates…**. Open the cat menu again to read the release notes, download or cancel. When ready, choose **Install … and Restart**. Finish dictation and recover any uninserted text first. If the app cannot replace itself, quit PP and repeat the DMG installation.
- **Start with your Mac** · Turn on **Open at Login**. Approve PP in Login Items if prompted. This refers to signing in to your Mac. There is no PP account.
- **Uninstall** · Choose **Uninstall PP → Move to Trash and Clear Settings**. This removes the running copy and its model, clears preferences, disables launch at login and restores PP’s keyboard mapping. Other copies remain on disk.

## What stays on your Mac

PP reads the clipboard only when you choose the clipboard command. It keeps no translation history. The last uninserted result stays in memory until copied, discarded, replaced or the app exits. The model exits after each section. macOS Look Up may briefly appear and may contact Apple before PP receives a result. Choose **Translate Clipboard** to avoid the system Look Up step.

Only user-requested update checks, downloads and release notes use GitHub. They do not include your translations, voice recordings or clipboard text.

## For developers

[Build and test](docs/testing.md) · [Contribute](CONTRIBUTING.md) · [Report a security issue](SECURITY.md) · [MIT license](LICENSE) · [Third-party notices](THIRD_PARTY.md)

[![CI](https://github.com/Sigma711/pp/actions/workflows/ci.yml/badge.svg)](https://github.com/Sigma711/pp/actions/workflows/ci.yml)
