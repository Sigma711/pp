# Contributing to PP

**English** · [简体中文](docs/i18n/zh-Hans/CONTRIBUTING.md) · [繁體中文](docs/i18n/zh-Hant/CONTRIBUTING.md) · [Español](docs/i18n/es/CONTRIBUTING.md) · [Français](docs/i18n/fr/CONTRIBUTING.md) · [Português](docs/i18n/pt/CONTRIBUTING.md) · [Deutsch](docs/i18n/de/CONTRIBUTING.md) · [Русский](docs/i18n/ru/CONTRIBUTING.md) · [العربية](docs/i18n/ar/CONTRIBUTING.md) · [فارسی](docs/i18n/fa/CONTRIBUTING.md) · [Bahasa](docs/i18n/id/CONTRIBUTING.md) · [日本語](docs/i18n/ja/CONTRIBUTING.md) · [한국어](docs/i18n/ko/CONTRIBUTING.md)

Start with a small reproducible example. For interaction changes, describe the triggering action, focus before and after it, and what happens without permissions. Use synthetic text and remove personal information from screenshots and logs.

1. Create a branch for one change. Keep application logic in Rust under `src/`. Limit Swift in `macos/` to native views and system adapters.
2. Write a regression test at the boundary that failed. Use temporary directories and fake services for login items, keyboard mappings and removal.
3. Run `make format` and `make test`. Run `make verify` for engine, packaging or bridge changes.
4. Open a pull request with the problem, the change and the checks you ran. Include light and dark screenshots for visible changes. Document any hardware checks still needed.

Use lowercase directory names. Keep the standard locale tags in `resources/` and the macOS bundle layout intact. Use snake_case for Rust modules and type names for Swift view files.

Write comments, canonical documentation and repository metadata in English. Keep interface strings in `resources/*.lproj` and translated documentation in `docs/i18n/<locale>/`. Update all 13 languages together.

Keep changes reviewable. Explain ownership, cancellation and failure cases where they are easy to miss. Do not commit downloaded models, credentials, signed builds or recordings.

Contributions are accepted under the project's MIT license. Be respectful, review the code rather than the author, and give specific, actionable feedback.
