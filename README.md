<img src="assets/PP.png" width="82" alt="PP, a silver tabby">

# PP

**Translate a passage. Dictate into the app you already use.** PP lives in your Mac’s menu bar. Translation and dictation run on your device. No account or API key is required.

[**Download PP for Mac ↓**](https://github.com/Sigma711/pp/releases/latest) · [What’s new](https://github.com/Sigma711/pp/releases/latest) · [Troubleshooting](#if-something-goes-wrong)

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

Select **Good morning** in TextEdit. Right-click and choose **Services → Translate with PP**. If your app hides Services, try its application menu. For text you already copied, choose **Translate Clipboard** from the cat menu.

**Translate in place.** Click the cat and choose **Translate Selected Text**. Approve Accessibility access if needed, then return to the text and try again. To assign a shortcut, open **Settings** and click **Record Shortcut…**. It starts unassigned. Neither action simulates Copy or falls back to an old clipboard item.

**Choose the language.** In **Translate to → Automatic**, Chinese translates to English and other languages translate to Chinese. In **Settings**, change the default or add a source language and choose its target. A specific rule wins over the default. Selecting a fixed target in the menu overrides the rules until you choose Automatic or edit a rule. Detection runs on your Mac and can be ambiguous for short words or mixed languages.

**Keep several results.** Pin a translation, drag its header to one side and translate another passage. Click outside to dismiss only the temporary result. Use **×** on a pinned card or choose **Close All Translations** from the cat menu. Long originals start collapsed above the translation. Hover to reveal a scrollbar when the result overflows.

**Find more controls.** Open **Settings → More Settings** for dictation, permissions, long-text context, interface language and removal. Choose **Settings → General → Appearance** to follow your Mac (the default) or switch PP to light or dark. Changes apply immediately to open cards. Under **More Settings → Interface Language**, choose English, Simplified or Traditional Chinese, Spanish, French, Portuguese, German, Russian, Arabic, Persian, Bahasa, Japanese or Korean.

## Look up a word or dictate

| I want to… | What to do |
| --- | --- |
| Translate a word without copying | Open **Settings → More Settings → Permissions → Allow Accessibility Access…**. In the settings page that opens, turn on **PP**. If missing, click **+** and choose PP from Applications. PP checks for approval for two minutes. After that, click the cat to reconnect. |
| Look up a word | In a supported app, Control-click a word and choose **Look Up**, or use the trackpad gesture you use for Look Up. Selecting text on its own does nothing. |
| Type by speaking | Enable Accessibility as above. Under **Permissions**, choose **Allow Microphone & Speech Recognition…** and approve both requests. Under **Dictation**, pick **Dictation Language** to match what you speak. Click a text field and tap **F5** to begin. Tap **F5** again to insert the transcript. |
| Speak one language and type another | Select the output under **Translate to**, then open **Settings → More Settings → Dictation → Dictate and Translate to**. To switch back, choose **Dictate Without Translating**. |
| Translate a long document | Select the passage and choose **Translate Selected Text**. PP translates it in sections. Leave **Use Previous Context in Long Texts** on for continuity. Turn it off for unrelated passages. Closing the card cancels remaining work. |

Short whiskers mean original dictation. Long whiskers mean translated dictation. In both modes, the cat smiles only while recording.

## If something goes wrong

- **Only the macOS dictionary appears.** Check PP under **System Settings → Privacy & Security → Accessibility**. Open the cat menu to reconnect. Some apps do not expose their Look Up popover. Try the selection command or Services instead.

- **No window appeared.** Look for the cat in the menu bar. Click it to see the commands.
- **F5 starts Apple Dictation.** In PP, choose **Remap Microphone Key to F5…** and confirm. PP restores its mapping when you quit. Avoid other remapping tools while this is enabled.
- **The microphone is blocked.** Choose the permission command again to open the relevant privacy settings. Check that on-device recognition is available for your language. The default is Mandarin Chinese (China).
- **My words were not inserted.** Click the cat and choose **Copy Uninserted Text**. PP avoids typing into a different field if you move focus. A recording ends automatically after 60 seconds.

<img src="docs/report.png" width="320" alt="A short error message with a recovery hint">

## Updates, startup and removal

- **Update** · Open **About PP** to see the version, release notes and update status. PP checks daily by default. Under **Settings**, choose hourly, daily or weekly, or turn off automatic checks to hide the frequency picker. Automatic downloads are off by default. When a download is verified, choose whether to install and restart or wait. A deferred download is cleared when you quit.
- **Start with your Mac** · Turn on **Settings → Open at Login**. Approve PP in Login Items if prompted. This refers to signing in to your Mac. There is no PP account.
- **Uninstall** · Choose **Settings → More Settings → Uninstall PP → Move to Trash and Clear Settings**. This removes the running copy and its model, clears preferences, disables launch at login and restores PP’s keyboard mapping. Other copies remain on disk.

## What stays on your Mac

PP reads the clipboard only when you choose the clipboard command. It keeps no translation history. The last uninserted result stays in memory until copied, discarded, replaced or the app exits. The model exits after each section. macOS Look Up may briefly appear and may contact Apple before PP receives a result. Choose **Translate Clipboard** to avoid the system Look Up step.

Update checks and downloads contact GitHub. Turn off automatic checks and downloads for manual updates only. They do not include your translations, voice recordings or clipboard text.

## For developers

[Build and test](docs/testing.md) · [Contribute](CONTRIBUTING.md) · [Report a security issue](SECURITY.md) · [MIT license](LICENSE) · [Third-party notices](THIRD_PARTY.md)

[![CI](https://github.com/Sigma711/pp/actions/workflows/ci.yml/badge.svg)](https://github.com/Sigma711/pp/actions/workflows/ci.yml)
