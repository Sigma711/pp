# PP 开发与验证

[PP](README.md) · [English](../../testing.md)

## 构建

在运行 macOS 27 或更新版本的 Apple 芯片 Mac 上，安装 macOS 27 SDK（含 Swift）、稳定版 Rust 的 `aarch64-apple-darwin` 目标、Clippy、rustfmt 和 Python 3.9 或更高版本。首次构建会下载约 1.35 GB 的翻译模型和 arm64 运行时，并校验 SHA-256。授权前将应用放在固定位置。

```sh
git clone https://github.com/Sigma711/pp.git
cd pp
make build
open dist/PP.app
```

## 自动化测试

`make test` 检查 Rust、Swift、权限和快捷键逻辑、多语言资源及离屏界面布局。`make smoke` 再构建应用，检查各语言的菜单并翻译三段短文。`make verify` 还会用开启和关闭上下文两种配置翻译五段长文。`make format` 统一代码格式。

## 打包与发布

`make verify` 通过后，运行 `./package.sh`。在 `dist/release/` 中校验 `shasum -a 256 -c SHA256SUMS`。打包会校验签名并测试完整 ZIP 和复用本地模型的增量 ZIP。更新 `CHANGELOG.md`，用 `./scripts/release-notes.sh v0.1.4` 预览发布说明，替换为实际版本。在 `main` 手动运行发布工作流，填入实际标签和经 Apple 芯片真机验证的 `git rev-parse HEAD`（`verified_commit`）。工作流用该提交重新构建，并将相同文件发布到 GHCR 和 GitHub Releases。

## 自签名发布

发布流程要求完整配置一种签名方式。使用自签名时，把固定证书的 40 位 SHA-1 指纹填入公开的仓库 Actions 变量 `PP_SELF_SIGNED_SHA1`。将经 Base64 编码、受密码保护的 PKCS#12 签名身份及其密码分别存为 Actions Secret `PP_SELF_SIGNED_P12_BASE64` 和 `PP_SELF_SIGNED_P12_PASSWORD`。将 Developer ID 相关设置留空。配置缺失或指纹不匹配会中止发布。

本机可设置 `PP_SELF_SIGNED_SHA1`，使用登录钥匙串中匹配的签名身份。后续发布沿用同一张证书和包标识符 `local.lilt.mac`。验证应用内更新接受同一张证书，拒绝不同的证书。Apple 不信任自签名证书，也未公证应用。从临时签名版本首次升级时，检查 macOS 是否要求重新授权。

## Developer ID 签名

发布仓库设置 Actions 变量 `PP_APPLE_TEAM_ID`，并配置 `PP_DEVELOPER_ID_P12_BASE64` 和 `PP_DEVELOPER_ID_P12_PASSWORD` 两个 Secret。工作流会在 GitHub 托管运行器的临时钥匙串中导入 Developer ID Application 签名证书。轮换证书时保留团队 ID，凭据缺失会中止发布。本地默认使用临时签名。有现成签名身份时，可设置 `PP_CODESIGN_IDENTITY` 和 `PP_APPLE_TEAM_ID`。从临时签名版本首次升级时，macOS 可能要求重新授权。

## 手动验收

在专用于测试的 macOS 账户中验证权限、F5、登录启动和升级。在普通多行编辑器中用 F5 听写并替换选区，检查其他文字和剪贴板。切换插入点或遇到无法直接写入的编辑器时，从菜单复制未插入的文字。密码框内不应开始录音。用 TextEdit 和 Safari 测试系统查询，再验证长文滚动、深浅色切换和增量更新回退。
