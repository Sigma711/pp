# 타사 고지 사항

[PP](README.md) · [English](../../../THIRD_PARTY.md)

| 구성 요소 | 용도 | 라이선스 |
| --- | --- | --- |
| [Rust 의존성](../../../Cargo.lock) | 시스템 연동 및 직렬화 | [Rust](../../../assets/Rust-licenses.txt) |
| [regex-lite 0.1.9](https://crates.io/crates/regex-lite/0.1.9) | 텍스트 보호 | [MIT](../../../assets/Rust-licenses.txt) |
| [llama.cpp b13852](https://github.com/ggml-org/llama.cpp/releases/tag/b13852) | 로컬 추론 | [MIT](https://github.com/ggml-org/llama.cpp/blob/b13852/LICENSE) |
| [Tencent Hy-MT3-1.8B GGUF](https://huggingface.co/tencent/Hy-MT3-1.8B-GGUF) | Q4_K_M · 양자화 가중치와 언어 표 | [Apache-2.0](https://huggingface.co/tencent/Hy-MT3-1.8B-GGUF/blob/main/LICENSE.txt) |
| [Open English Wordnet 2026](https://github.com/globalwordnet/english-wordnet/releases/tag/2026-edition) | 오프라인 조회용으로 추출한 영어 표제어 및 뜻풀이 | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), [Princeton WordNet](https://github.com/globalwordnet/english-wordnet/blob/2026-edition/WNDB_License.txt) |
| [영어판 위키낱말사전 기여자](https://en.wiktionary.org/wiki/Wiktionary:Copyrights) · [Kaikki](https://kaikki.org/dictionary/rawdata.html) | [Wiktextract](https://github.com/tatuylonen/wiktextract)로 추출해 PP가 오프라인 조회용으로 묶은 영어 이외의 표제어와 뜻풀이 | [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) |

영어 사전 데이터는 프린스턴 대학교의 WordNet 3.1을 바탕으로 합니다. Open English Wordnet 팀과 프린스턴 대학교의 라이선스 고지를 앱에 포함합니다.

[assets/languages.tsv](../../../assets/languages.tsv) · 표에는 코드와 영어 이름이 있습니다. 모델과 실행 환경의 출처, 체크섬과 라이선스는 앱에 포함됩니다.

`Contents/Resources/Engine`
