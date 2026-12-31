# Third-party notices

| Component | Use | License |
| --- | --- | --- |
| [Rust dependencies](Cargo.lock) | Platform bindings and serialization | [Bundled notices](Assets/Rust-licenses.txt) |
| [regex-lite 0.1.9](https://crates.io/crates/regex-lite/0.1.9) | Text protection | [MIT](Assets/Rust-licenses.txt) |
| [llama.cpp b13852](https://github.com/ggml-org/llama.cpp/releases/tag/b13852) | Local inference | [MIT](https://github.com/ggml-org/llama.cpp/blob/b13852/LICENSE) |
| [Tencent Hy-MT3-1.8B GGUF](https://huggingface.co/tencent/Hy-MT3-1.8B-GGUF) | Q4_K_M weights and language table | [Apache-2.0](https://huggingface.co/tencent/Hy-MT3-1.8B-GGUF/blob/main/LICENSE.txt) |

Assets/languages.tsv reformats the model card language list as tab-separated code and English name. The model and runtime are fetched separately. Their source URLs, hashes and licenses are packaged under Contents/Resources/Engine.
