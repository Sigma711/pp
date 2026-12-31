# PP の開発と検証

[PP](README.md) · [English](../../testing.md)

## ビルド

macOS 27 以降を搭載した Apple シリコンの Mac を使用します。Swift を含む macOS 27 SDK、安定版 Rust の `aarch64-apple-darwin` ターゲット、Clippy、rustfmt、Python 3.9 以降をインストールしてください。初回ビルドでは約 1.35 GB の翻訳モデルと arm64 ランタイムを取得し、SHA-256 を検証します。権限を付与する前に、アプリを今後も使う場所へ移動してください。

```sh
git clone https://github.com/Sigma711/pp.git
cd pp
make build
open dist/PP.app
```

## 自動テスト

`make test` は Rust、Swift、権限、ショートカット、各言語のリソース、画面外の AppKit レイアウトを検証します。`make smoke` はアプリをビルドし、全言語のメニューと短い翻訳例 3 件を確認します。`make verify` はさらに 5 セクションの文書を文脈あり・なしの両方で翻訳します。コードの整形には `make format` を使用します。

## パッケージとリリース

`make verify` の後に `./package.sh` を実行し、`dist/release/` で `shasum -a 256 -c SHA256SUMS` を実行します。パッケージ作成時に署名と、フル ZIP およびインストール済みモデルを再利用する差分 ZIP からのアップデートを検証します。`CHANGELOG.md` を更新し、`./scripts/release-notes.sh v0.1.2` のタグを対象バージョンに置き換えてリリースノートを確認します。`main` から手動でワークフローを起動し、タグと、Apple シリコンの実機で検証した `git rev-parse HEAD` の値を `verified_commit` に指定します。同じファイルが GHCR と GitHub Releases に公開されます。

## Developer ID 署名

Actions の変数 `PP_APPLE_TEAM_ID` と、シークレット `PP_DEVELOPER_ID_P12_BASE64` と `PP_DEVELOPER_ID_P12_PASSWORD` を設定します。ワークフローは GitHub ホステッドランナーの一時キーチェーンに Developer ID Application の署名 ID をインポートします。証明書を更新する際も同じ Team ID を保持してください。必要な認証情報が欠けていればリリースが中断されます。ローカルビルドは既定でアドホック署名を使います。既存の署名 ID を使うには `PP_CODESIGN_IDENTITY` と `PP_APPLE_TEAM_ID` を設定してください。アドホック署名版から初めてアップデートする際は、macOS が再度権限を求めることがあります。

3 項目とも未設定の場合はアドホック署名で公開します。一部だけ設定すると公開を中止します。

## 手動検証

テスト用の macOS アカウントで、権限、F5、ログイン時の起動、アップデートを確認します。複数行のエディタで選択範囲を音声入力で置き換え、周囲の文章とクリップボードを確認します。カーソルを移動したときや直接挿入できないエディタでは、PP のメニューから結果をコピーできることを確認します。パスワード欄では録音が始まらないことを確認してください。TextEdit と Safari でシステムの「調べる」を試し、ライト／ダーク外観と、モデルが一致しない場合のフル ZIP への切り替えも確認します。
