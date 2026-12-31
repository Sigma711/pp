# Contributing to PP

Start with a small reproducible example. For interaction changes, describe the triggering action, focus before and after it, and what happens without permissions. Use synthetic text and remove personal information from screenshots and logs.

1. Create a branch for one change. Keep application logic in Rust under `src/`. Limit Swift in `macos/` to native views and system adapters.
2. Write a regression test at the boundary that failed. Use temporary directories and fake services for login items, keyboard mappings and removal.
3. Run `make format` and `make test`. Run `make verify` for engine, packaging or bridge changes.
4. Open a pull request with the problem, the change and the checks you ran. Include light and dark screenshots for visible changes. Document any hardware checks still needed.

Use lowercase directory names. Keep the standard locale tags in `resources/` and the macOS bundle layout intact. Use snake_case for Rust modules and type names for Swift view files.

Write comments, documentation and repository metadata in English. Keep localized interface strings in the matching `resources/*.lproj` directories. Update all five locales together.

Keep changes reviewable. Explain ownership, cancellation and failure cases where they are easy to miss. Do not commit downloaded models, credentials, signed builds or recordings.

Contributions are accepted under the project's MIT license. Be respectful, review the code rather than the author, and give specific, actionable feedback.
