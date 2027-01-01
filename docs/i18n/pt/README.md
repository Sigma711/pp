# PP · v0.1.4

[English](../../../README.md) · [简体中文](../zh-Hans/README.md) · [繁體中文](../zh-Hant/README.md) · [Español](../es/README.md) · [Français](../fr/README.md) · **Português** · [Deutsch](../de/README.md) · [Русский](../ru/README.md) · [العربية](../ar/README.md) · [فارسی](../fa/README.md) · [Bahasa](../id/README.md) · [日本語](../ja/README.md) · [한국어](../ko/README.md)

Traduza textos e dite no aplicativo que você já está usando. O PP fica na barra de menus e processa textos e voz no próprio Mac. Não precisa de conta nem de chave de API. É necessário um Mac com chip da Apple e macOS 27 ou posterior. O aplicativo, com o modelo de tradução, ocupa cerca de 1,4 GB.

[Baixar PP](https://github.com/Sigma711/pp/releases/latest) · [Notas da versão](CHANGELOG.md)

## Instalação

1. Baixe o arquivo `.dmg` na página de versões.
2. Abra o arquivo e arraste **PP** para **Aplicativos**. Ejete a imagem de disco pelo Finder.
3. Abra o PP em **Aplicativos**. Um gato aparece na barra de menus.

O PP é distribuído com um certificado autoassinado em que a Apple não confia. A Apple não notarizou o aplicativo. Se o macOS bloquear a abertura, confira a origem do arquivo e consulte [o guia da Apple](https://support.apple.com/102445) antes de autorizar.

## Tradução

- Selecione um texto e, no menu do gato, escolha **Traduzir texto selecionado**. Se precisar conceder acesso, vá a **Ajustes → Permissões → Permitir acesso à acessibilidade…**. Nos aplicativos compatíveis com os serviços do macOS, você também pode clicar com o botão direito na seleção e usar **Serviços → Traduzir com o PP**.
- Para traduzir um texto já copiado, use **Traduzir área de transferência**. Em **Ajustes → Geral → Atalho de teclado** você pode configurar e apagar cada um dos dois atalhos separadamente. Ambos começam sem atalho.
- Em **Ajustes → Tradução → Idioma de destino**, escolha um idioma fixo ou **Usar regras de idioma**. Por padrão, chinês vai para inglês e os demais idiomas vão para chinês. É possível alterar o destino principal ou criar uma regra para um idioma de origem específico.
- Fixe um cartão para mantê-lo aberto enquanto traduz outro texto. Feche pelo **×** ou use **Fechar todas as traduções** no menu do gato.

Pressione com força uma palavra para consultá-la no macOS. Se aparecer apenas o dicionário, traduza a seleção. O PP divide textos longos em trechos. Desative **Usar o contexto anterior em textos longos** se os trechos forem independentes.

## Ditado e solução de problemas

- Em **Ajustes → Permissões**, permita acessibilidade, microfone e reconhecimento de fala. Em **Ditado**, escolha o **Idioma do ditado**. Clique em um campo e aperte **F5** para começar. Aperte novamente para inserir o resultado. Ative **Traduzir ditado** para traduzir antes de inserir.
- O painel continua aberto quando você clica fora dele. Ele mostra as correções em tempo real e, se ativada, a tradução logo abaixo. Use **×**, **F5** ou o atalho opcional **Inserir texto e encerrar o ditado** para inserir o resultado final. Se o foco mudou, copie o resultado pelo menu do PP. Cancele o ditado para descartá-lo.
- Se a tecla abrir o ditado do macOS, escolha **Remapear a tecla do microfone para F5…** em **Ditado**. O PP restaura a tecla ao sair.
- Se o texto não foi inserido, escolha **Copiar texto não inserido**. Se a tradução de uma seleção falhar, confira a permissão de acessibilidade nos Ajustes do Sistema e abra novamente o menu do gato. Você pode usar os Serviços ou traduzir pela área de transferência.

## Atualizações e desinstalação

- Em **Sobre o PP**, confira a versão, as notas e o andamento da atualização. Em **Ajustes → Atualizações**, configure a frequência e os downloads automáticos. Por padrão, a verificação é diária e o PP pede confirmação para instalar e reiniciar. A atualização substitui o aplicativo no mesmo local e remove a cópia anterior após concluir a transição. Da versão 0.1.1 ou anterior, é preciso baixar uma atualização completa uma vez. Depois, o download pode ser menor se o modelo instalado for compatível.
- Para abrir o PP ao entrar no Mac, ative **Abrir ao iniciar sessão** em **Ajustes → Geral**.
- Para remover a cópia atual e seus ajustes, desativar a abertura automática e restaurar a tecla, use **Ajustes → Geral → Desinstalar o PP → Mover para o Lixo e apagar ajustes**.

## Atualizações do modelo e notas sobre palavras

Quando houver uma atualização do modelo de tradução, abra **Sobre o PP → Modelo** para baixá-la. O PP procura atualizações do modelo com a mesma frequência das atualizações do aplicativo e as baixa quando você pede. O PP verifica a assinatura das informações da atualização e o arquivo baixado antes de usar o modelo na próxima tradução. Se o download ou a verificação falhar, o PP usa o modelo anterior ou o incluído no aplicativo. O modelo incluído funciona offline. Desinstalar o PP pelos Ajustes também apaga os modelos e dicionários baixados.

O PP procura cada palavra no dicionário do idioma de origem. Os verbetes em inglês vêm do Open English Wordnet 2026. Os demais vêm da edição em inglês do Wikcionário, via Kaikki e Wiktextract. O modelo local traduz as acepções encontradas para o idioma de destino que você escolheu. A tradução pode ser imprecisa. Se necessário, o PP consulta outros dicionários instalados e omite a nota se não encontrar uma correspondência.

O PP inclui dicionários de chinês, inglês, espanhol, francês, português, russo, japonês e coreano. Você pode baixar ou remover outros dicionários nos **Ajustes**. Depois de instalados, eles funcionam offline e independem do dicionário do macOS. A cobertura varia conforme o idioma e o sistema de escrita.

Nos aplicativos compatíveis, você ainda poderá usar a busca do macOS. Se aparecer apenas o dicionário do sistema, experimente **Traduzir texto selecionado**.

## Privacidade

O PP não mantém histórico de traduções e só lê a área de transferência quando você aciona o comando correspondente. O ditado não inserido fica temporariamente na memória. As atualizações são consultadas e baixadas do GitHub. A busca integrada do macOS pode acessar serviços da Apple.

---

[Notas da versão](CHANGELOG.md) · [Desenvolvimento e verificação do PP](testing.md) · [Contribuir com o PP](CONTRIBUTING.md) · [Relatar falhas de segurança](SECURITY.md) · [Avisos de terceiros](THIRD_PARTY.md) · [MIT](../../../LICENSE)
