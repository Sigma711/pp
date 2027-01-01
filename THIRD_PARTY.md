# Third-party notices

**English** · [简体中文](docs/i18n/zh-Hans/THIRD_PARTY.md) · [繁體中文](docs/i18n/zh-Hant/THIRD_PARTY.md) · [Español](docs/i18n/es/THIRD_PARTY.md) · [Français](docs/i18n/fr/THIRD_PARTY.md) · [Português](docs/i18n/pt/THIRD_PARTY.md) · [Deutsch](docs/i18n/de/THIRD_PARTY.md) · [Русский](docs/i18n/ru/THIRD_PARTY.md) · [العربية](docs/i18n/ar/THIRD_PARTY.md) · [فارسی](docs/i18n/fa/THIRD_PARTY.md) · [Bahasa](docs/i18n/id/THIRD_PARTY.md) · [日本語](docs/i18n/ja/THIRD_PARTY.md) · [한국어](docs/i18n/ko/THIRD_PARTY.md)

| Component | Use | License |
| --- | --- | --- |
| [Rust dependencies](Cargo.lock) | Platform bindings and serialization | [Bundled notices](assets/Rust-licenses.txt) |
| [regex-lite 0.1.9](https://crates.io/crates/regex-lite/0.1.9) | Text protection | [MIT](assets/Rust-licenses.txt) |
| [llama.cpp b13852](https://github.com/ggml-org/llama.cpp/releases/tag/b13852) | Local inference | [MIT](https://github.com/ggml-org/llama.cpp/blob/b13852/LICENSE) |
| [Tencent Hy-MT3-1.8B GGUF](https://huggingface.co/tencent/Hy-MT3-1.8B-GGUF) | Q4_K_M weights and language table | [Apache-2.0](https://huggingface.co/tencent/Hy-MT3-1.8B-GGUF/blob/main/LICENSE.txt) |
| [Open English Wordnet 2026](https://github.com/globalwordnet/english-wordnet/releases/tag/2026-edition) | English headwords and definitions extracted for offline lookup | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), [Princeton WordNet](https://github.com/globalwordnet/english-wordnet/blob/2026-edition/WNDB_License.txt) |
| [English Wiktionary contributors](https://en.wiktionary.org/wiki/Wiktionary:Copyrights) · [Kaikki](https://kaikki.org/dictionary/rawdata.html) | Headwords and definitions for languages other than English, extracted with [Wiktextract](https://github.com/tatuylonen/wiktextract) and packaged by PP for offline lookup | [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) |

The app bundles the license notices from the Open English Wordnet team and Princeton University, whose WordNet 3.1 forms the basis of the English dictionary data.

assets/languages.tsv reformats the model card language list as tab-separated code and English name. The model and runtime are fetched separately. Their source URLs, hashes and licenses are packaged under Contents/Resources/Engine.
