# サードパーティーに関する表示

[PP](README.md) · [English](../../../THIRD_PARTY.md)

| コンポーネント | 用途 | ライセンス |
| --- | --- | --- |
| [Rust 依存関係](../../../Cargo.lock) | システム連携とシリアル化 | [Rust](../../../assets/Rust-licenses.txt) |
| [regex-lite 0.1.9](https://crates.io/crates/regex-lite/0.1.9) | テキスト保護 | [MIT](../../../assets/Rust-licenses.txt) |
| [llama.cpp b13852](https://github.com/ggml-org/llama.cpp/releases/tag/b13852) | ローカル推論 | [MIT](https://github.com/ggml-org/llama.cpp/blob/b13852/LICENSE) |
| [Tencent Hy-MT3-1.8B GGUF](https://huggingface.co/tencent/Hy-MT3-1.8B-GGUF) | Q4_K_M · 量子化された重みと言語表 | [Apache-2.0](https://huggingface.co/tencent/Hy-MT3-1.8B-GGUF/blob/main/LICENSE.txt) |
| [Open English Wordnet 2026](https://github.com/globalwordnet/english-wordnet/releases/tag/2026-edition) | オフライン検索用に抽出した英語の見出し語と語義 | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), [Princeton WordNet](https://github.com/globalwordnet/english-wordnet/blob/2026-edition/WNDB_License.txt) |
| [英語版ウィクショナリーの執筆者](https://en.wiktionary.org/wiki/Wiktionary:Copyrights) · [Kaikki](https://kaikki.org/dictionary/rawdata.html) | 英語以外の見出し語と語義を [Wiktextract](https://github.com/tatuylonen/wiktextract) で抽出し、PP がオフライン検索用にパッケージ化 | [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) |

英語の辞書データの基となるのはプリンストン大学の WordNet 3.1 です。Open English Wordnet チームとプリンストン大学のライセンス表示をアプリに同梱します。

[assets/languages.tsv](../../../assets/languages.tsv) · 表にはコードと英語名が含まれます。モデルと実行環境の入手元、ハッシュ、ライセンスはアプリに同梱されています。

`Contents/Resources/Engine`
