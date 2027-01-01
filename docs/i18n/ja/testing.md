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

`make verify` の後に `./package.sh` を実行し、`dist/release/` で `shasum -a 256 -c SHA256SUMS` を実行します。パッケージ作成時に署名と、フル ZIP およびインストール済みモデルを再利用する差分 ZIP からのアップデートを検証します。`CHANGELOG.md` を更新し、`./scripts/release-notes.sh v0.1.3` のタグを対象バージョンに置き換えてリリースノートを確認します。`main` から手動でワークフローを起動し、タグと、Apple シリコンの実機で検証した `git rev-parse HEAD` の値を `verified_commit` に指定します。同じファイルが GHCR と GitHub Releases に公開されます。

## 自己署名証明書での配布

配布ワークフローでは署名方式を 1 つ選び、必要な項目をすべて設定します。自己署名証明書を使う場合は、証明書の 40 桁の SHA-1 フィンガープリントをリポジトリの公開 Actions 変数 `PP_SELF_SIGNED_SHA1` に設定します。パスワードで保護した PKCS#12 の署名 ID を Base64 形式にしてシークレット `PP_SELF_SIGNED_P12_BASE64` に、パスワードを `PP_SELF_SIGNED_P12_PASSWORD` に保存します。Developer ID の設定は空にしてください。設定に不足がある場合やフィンガープリントが一致しない場合は公開を中止します。

ローカルでは `PP_SELF_SIGNED_SHA1` を指定し、ログインキーチェーンにある対応する署名 ID を使えます。次回以降の公開でも同じ証明書とバンドル ID `local.lilt.mac` を使ってください。アプリ内アップデートが同じ証明書を受け入れ、異なる証明書を拒否することを確認します。Apple はこの証明書を信頼せず、アプリは公証を受けていません。アドホック署名版から更新するときは、macOS から再度権限を求められるか確認してください。

## Developer ID 署名

Actions の変数 `PP_APPLE_TEAM_ID` と、シークレット `PP_DEVELOPER_ID_P12_BASE64` と `PP_DEVELOPER_ID_P12_PASSWORD` を設定します。ワークフローは GitHub ホステッドランナーの一時キーチェーンに Developer ID Application の署名 ID をインポートします。証明書を更新する際も同じ Team ID を保持してください。必要な認証情報が欠けていればリリースが中断されます。ローカルビルドは既定でアドホック署名を使います。既存の署名 ID を使うには `PP_CODESIGN_IDENTITY` と `PP_APPLE_TEAM_ID` を設定してください。アドホック署名版から初めてアップデートする際は、macOS が再度権限を求めることがあります。

## 手動検証

テスト用の macOS アカウントで、権限、F5、ログイン時の起動、アップデートを確認します。複数行のエディタで選択範囲を音声入力で置き換え、周囲の文章とクリップボードを確認します。カーソルを移動したときや直接挿入できないエディタでは、PP のメニューから結果をコピーできることを確認します。パスワード欄では録音が始まらないことを確認してください。TextEdit と Safari でシステムの「調べる」を試し、ライト／ダーク外観と、モデルが一致しない場合のフル ZIP への切り替えも確認します。
