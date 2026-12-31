# Desenvolvimento e verificação do PP

[PP](README.md) · [English](../../testing.md)

## Compilação

Use um Mac com chip da Apple e macOS 27 ou posterior, o SDK do macOS 27 com Swift, Rust estável com o alvo `aarch64-apple-darwin`, Clippy, rustfmt e Python 3.9 ou posterior. A primeira compilação baixa cerca de 1,35 GB do modelo de tradução e o ambiente arm64 e verifica as somas SHA-256. Coloque o app em um local fixo antes de conceder permissões.

```sh
git clone https://github.com/Sigma711/pp.git
cd pp
make build
open dist/PP.app
```

## Testes automatizados

`make test` verifica Rust, Swift, permissões, atalhos, recursos de idioma e o layout AppKit fora da tela. `make smoke` também compila o app, verifica o menu em todos os idiomas e traduz três exemplos curtos. `make verify` acrescenta a tradução de um documento com cinco seções, com e sem contexto. Use `make format` para formatar o código.

## Empacotamento e publicação

Após `make verify`, execute `./package.sh`. Em `dist/release/`, execute `shasum -a 256 -c SHA256SUMS`. O empacotamento verifica a assinatura e testa o ZIP completo e o ZIP diferencial, que reutiliza o modelo instalado. Atualize `CHANGELOG.md` e confira as notas com `./scripts/release-notes.sh v0.1.2`, usando a tag da versão. Dispare o fluxo manualmente em `main`, informando a tag e a saída de `git rev-parse HEAD` como `verified_commit` após a verificação em um Mac com chip da Apple. Os mesmos arquivos são publicados no GHCR e no GitHub Releases.

## Assinatura Developer ID

Configure a variável do Actions `PP_APPLE_TEAM_ID` e os segredos `PP_DEVELOPER_ID_P12_BASE64` e `PP_DEVELOPER_ID_P12_PASSWORD`. O fluxo importa a identidade Developer ID Application para um chaveiro temporário em um executor hospedado pelo GitHub. Mantenha o ID da equipe ao renovar o certificado. A publicação é interrompida se faltarem credenciais. A assinatura local padrão é ad hoc. Para usar uma identidade já instalada, defina `PP_CODESIGN_IDENTITY` e `PP_APPLE_TEAM_ID`. A primeira atualização a partir de uma versão ad hoc pode pedir novas permissões.

Sem nenhum dos três valores, a versão recebe uma assinatura ad hoc. Uma configuração parcial interrompe a publicação.

## Verificação manual

Em uma conta de teste do macOS, verifique permissões, F5, abertura ao iniciar a sessão e atualização. Dite sobre uma seleção em um editor de várias linhas e confira o texto ao redor e a área de transferência. Se o cursor mudar ou o editor não permitir inserção direta, copie o resultado pelo menu. O microfone deve ficar desligado em campos de senha. Confira a consulta do sistema no TextEdit e no Safari, os modos claro e escuro e o uso do ZIP completo quando o modelo local não corresponder.
