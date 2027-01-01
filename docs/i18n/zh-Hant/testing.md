# PP 開發與驗證

[PP](README.md) · [English](../../testing.md)

## 建置

請在執行 macOS 27 或更新版本的 Apple 晶片 Mac 上，安裝 macOS 27 SDK（含 Swift）、穩定版 Rust 的 `aarch64-apple-darwin` 目標、Clippy、rustfmt，以及 Python 3.9 或更新版本。首次建置會下載約 1.35 GB 的翻譯模型及 arm64 執行環境，並驗證 SHA-256。授予權限前，請將 App 放在固定位置。

```sh
git clone https://github.com/Sigma711/pp.git
cd pp
make build
open dist/PP.app
```

## 自動化測試

`make test` 檢查 Rust、Swift、權限、快速鍵、語言資源和離屏介面版面。`make smoke` 會建置 App，檢查各語言選單並翻譯三段短文。`make verify` 也會分別在開啟與關閉上下文時翻譯五段長文。使用 `make format` 統一程式碼格式。

## 封裝與發布

`make verify` 通過後執行 `./package.sh`，並在 `dist/release/` 執行 `shasum -a 256 -c SHA256SUMS`。封裝時會檢查簽章，測試完整 ZIP 及重用本機模型的差異 ZIP。更新 `CHANGELOG.md`，將 `./scripts/release-notes.sh v0.1.4` 換上實際標籤以預覽發布說明。於 `main` 手動啟動發布工作流程，填入標籤及在 Apple 晶片 Mac 上驗證過的 `git rev-parse HEAD`（`verified_commit`）。工作流程會從指定提交重新建置，將相同檔案發布至 GHCR 和 GitHub Releases。

## 自簽發行

發行流程要求完整設定一種簽章方式。使用自簽時，將固定憑證的 40 碼 SHA-1 指紋填入公開的儲存庫 Actions 變數 `PP_SELF_SIGNED_SHA1`。將以 Base64 編碼、受密碼保護的 PKCS#12 簽署身分及其密碼分別存為 Actions Secret `PP_SELF_SIGNED_P12_BASE64` 與 `PP_SELF_SIGNED_P12_PASSWORD`。將 Developer ID 相關設定留空。缺少設定或指紋不符時會中止發行。

本機可設定 `PP_SELF_SIGNED_SHA1`，使用登入鑰匙圈中相符的簽署身分。後續發行沿用同一張憑證與套件識別碼 `local.lilt.mac`。驗證 App 內更新會接受同一張憑證，拒絕不同的憑證。Apple 不信任自簽憑證，也未公證 App。首次從臨時簽署的版本升級時，檢查 macOS 是否要求重新授權。

## Developer ID 簽章

在儲存庫的 Actions 設定 `PP_APPLE_TEAM_ID` 變數與 `PP_DEVELOPER_ID_P12_BASE64`、`PP_DEVELOPER_ID_P12_PASSWORD` 兩個密碼。工作流程會在 GitHub 託管執行器的暫存鑰匙圈匯入 Developer ID Application 身分。輪替憑證時請保留團隊 ID，缺少憑據會中止發布。本機預設使用 ad hoc 簽章。已有簽署身分時可設定 `PP_CODESIGN_IDENTITY` 與 `PP_APPLE_TEAM_ID`。從 ad hoc 版本首次升級時，macOS 可能再次要求授權。

## 手動驗收

以專供測試的 macOS 帳號檢查權限、F5、登入啟動與升級。用 F5 聽寫來取代多行編輯器中選取的文字，確認周圍內容及剪貼簿。變更插入點或遇到無法直接寫入的編輯器時，從選單拷貝未插入的文字。在密碼欄位不應開始錄音。於 TextEdit 及 Safari 測試「查詢」，並檢查長文捲動、深淺色外觀及差異更新回退。
