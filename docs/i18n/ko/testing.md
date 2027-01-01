# PP 개발 및 검증

[PP](README.md) · [English](../../testing.md)

## 빌드

macOS 27 이상을 실행하는 Apple Silicon Mac에서 Swift가 포함된 macOS 27 SDK, `aarch64-apple-darwin` 대상을 추가한 안정 버전 Rust, Clippy, rustfmt, Python 3.9 이상을 사용합니다. 첫 빌드에서는 약 1.35GB의 번역 모델과 arm64 런타임을 내려받고 SHA-256을 확인합니다. 권한을 부여하기 전에 앱을 계속 사용할 위치로 옮깁니다.

```sh
git clone https://github.com/Sigma711/pp.git
cd pp
make build
open dist/PP.app
```

## 자동 검증

`make test`는 Rust, Swift, 권한, 단축키, 언어 리소스와 화면 밖 AppKit 레이아웃을 검사합니다. `make smoke`는 앱을 빌드하고 모든 언어의 메뉴와 짧은 번역 예제 3개를 확인합니다. `make verify`는 문맥 적용 여부를 바꿔 5개 구간으로 된 문서도 번역합니다. 코드 정렬에는 `make format`을 사용합니다.

## 패키징 및 릴리스

`make verify`가 통과하면 `./package.sh`를 실행한 뒤 `dist/release/`에서 `shasum -a 256 -c SHA256SUMS`를 실행합니다. 패키징은 서명을 확인하고 전체 ZIP과 설치된 모델을 재사용하는 델타 ZIP의 업데이트를 검사합니다. `CHANGELOG.md`를 갱신하고 `./scripts/release-notes.sh v0.1.3`의 태그를 실제 버전으로 바꿔 릴리스 노트를 미리 봅니다. `main`에서 릴리스 워크플로를 수동 실행합니다. 태그와 Apple Silicon Mac에서 검증한 커밋의 `git rev-parse HEAD` 결과를 `verified_commit`에 입력합니다. 같은 파일이 GHCR과 GitHub Releases에 게시됩니다.

## 자체 서명 인증서로 배포

릴리스 워크플로에는 한 가지 서명 방식을 빠짐없이 설정해야 합니다. 자체 서명 인증서를 쓰려면 40자리 SHA-1 지문을 저장소의 공개 Actions 변수 `PP_SELF_SIGNED_SHA1`에 지정합니다. 암호로 보호한 PKCS#12 서명 ID를 Base64로 인코딩해 Actions 시크릿 `PP_SELF_SIGNED_P12_BASE64`에, 그 암호를 `PP_SELF_SIGNED_P12_PASSWORD`에 저장합니다. Developer ID 설정은 비워 둡니다. 설정이 빠졌거나 지문이 다르면 배포가 중단됩니다.

로컬 빌드에서는 `PP_SELF_SIGNED_SHA1`을 설정하고 로그인 키체인에서 일치하는 서명 ID를 사용할 수 있습니다. 이후 릴리스에도 같은 인증서와 번들 ID `local.lilt.mac`을 사용합니다. 앱 내 업데이트가 같은 인증서를 허용하고 다른 인증서를 거부하는지 확인합니다. Apple은 이 인증서를 신뢰하지 않으며 앱은 Apple의 공증을 받지 않았습니다. 임시 서명 버전에서 업데이트할 때 macOS가 권한을 다시 요청하는지 확인하세요.

## Developer ID 서명

Actions 변수 `PP_APPLE_TEAM_ID`와 시크릿 `PP_DEVELOPER_ID_P12_BASE64`, `PP_DEVELOPER_ID_P12_PASSWORD`를 설정합니다. 워크플로는 GitHub 호스팅 러너의 임시 키체인으로 Developer ID Application 서명 ID를 가져옵니다. 인증서를 갱신할 때 팀 ID를 유지합니다. 자격 증명이 빠지면 릴리스가 중단됩니다. 로컬 빌드는 기본으로 임시 서명을 사용합니다. 기존 서명 ID를 사용하려면 `PP_CODESIGN_IDENTITY`와 `PP_APPLE_TEAM_ID`를 지정합니다. 임시 서명 빌드에서 처음 업데이트할 때 macOS가 권한을 다시 요청할 수 있습니다.

## 수동 검증

테스트용 macOS 계정에서 권한, F5, 로그인 시 실행, 업데이트를 점검합니다. 여러 줄을 입력할 수 있는 편집기에서 선택한 텍스트를 받아쓰기로 바꾸고 주변 텍스트와 클립보드를 확인합니다. 커서를 옮겼거나 편집기에 직접 입력할 수 없다면 PP 메뉴에서 결과를 복사합니다. 암호 필드에서는 마이크가 켜지면 안 됩니다. TextEdit와 Safari에서 시스템 찾아보기를 실행하고 밝은 화면과 어두운 화면, 모델이 다를 때 전체 ZIP으로 전환되는지도 확인합니다.
