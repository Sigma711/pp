# Notas da versão

[PP](README.md) · [English](../../../CHANGELOG.md)

## 0.1.4

### ✨ Novidades

- **Consulte palavras offline.** O PP inclui oito dicionários. Adicione ou remova outros em **Ajustes → Dicionários**. O PP traduz no seu Mac os significados encontrados para o idioma que você escolher.
- **Acompanhe o ditado enquanto fala.** Um painel flutuante mostra a transcrição e, no modo de tradução, uma prévia do texto traduzido. Configure o atalho opcional **Inserir texto e encerrar o ditado** nos Ajustes.
- **Atualize o modelo de tradução separadamente.** Quando houver uma atualização do modelo, abra **Sobre o PP → Modelo** para baixá-la. O PP verifica a assinatura das informações da atualização e o arquivo baixado. Em seguida, usa o modelo na próxima tradução.

### 🛠 Melhorias

- A janela “Sobre o PP” mostra o tamanho do download ao lado da versão disponível do aplicativo.
- Desinstalar o PP pelos Ajustes também apaga os modelos e dicionários baixados.

### 🩹 Correções

- Ao encerrar o ditado traduzido, o PP usa a transcrição final mesmo que a prévia ainda esteja sendo atualizada.

## 0.1.3

### ✨ Novidades

- Antes de baixar uma atualização, o PP verifica se consegue localizar o aplicativo instalado e gravar arquivos na pasta de instalação.

### 🛠 Melhorias

- Se a atualização falhar, o PP informa se o problema ocorreu ao localizar o aplicativo, preparar a instalação, verificar a atualização ou substituir o aplicativo. A mensagem também sugere o que fazer a seguir.
- O PP agora é distribuído com um certificado autoassinado fixo. Ao atualizar uma cópia autoassinada, o PP verifica se a atualização usa o mesmo certificado.

### 🩹 Correções

- Quando o macOS executa o PP de um local temporário, o PP verifica o modelo de tradução do aplicativo instalado. Se for igual ao da nova versão, o PP pode usar o pacote de atualização menor.

Ao atualizar uma versão com assinatura ad hoc, talvez o macOS peça que você conceda as permissões novamente.

## 0.1.2

### ✨ Novidades

- Em **Ajustes → Geral**, você pode definir atalhos globais separados para traduzir o texto selecionado e o texto da área de transferência. Os dois são opcionais.
- Se o Mac já tiver o modelo de tradução da nova versão, o PP pode baixar uma atualização menor. As versões até a 0.1.1 continuam baixando o ZIP completo.

### 🛠 Melhorias

- Os ajustes estão organizados em Geral, Tradução, Ditado, Permissões e Atualizações. Na seção Tradução, você pode definir um idioma de destino fixo ou aplicar regras de idioma.
- A documentação e as notas da versão estão disponíveis nos 13 idiomas da interface.
- Versões de distribuição podem ser assinadas com a mesma identidade do Developer ID para facilitar o reconhecimento das próximas atualizações pelo macOS. Ao migrar de uma versão com assinatura ad hoc, talvez seja preciso conceder acesso novamente.
- As ações mais usadas ficam no menu principal do gato. Abra os Ajustes para alterar suas preferências.

### 🩹 Correções

- A atualização pelo app substitui o PP no local em que está instalado e remove a versão anterior após concluir a troca.
- F5 reconhece editores de várias linhas que aceitam a substituição pelo conteúdo do campo e pela seleção. Se a inserção direta não for possível, escolha **Copiar texto não inserido** no menu do gato.
- O F5 consulta o aplicativo ativo quando o macOS não informa o campo em foco. Corrigimos a inserção do ditado em áreas de texto simples do WebKit.

## 0.1.1

### ✨ Novidades

- **Traduza uma seleção.** Selecione o texto e use o menu do gato, um atalho à sua escolha ou **Serviços → Traduzir com o PP** em um app compatível. O conteúdo da área de transferência é preservado.
- **Mantenha várias traduções abertas.** Fixe os cartões lado a lado, arraste-os para onde quiser e feche todos de uma vez no menu do gato.
- **Escolha pares de idiomas.** O modo automático traduz do chinês para o inglês e dos demais idiomas para o chinês. Você pode mudar a regra padrão e adicionar exceções nos Ajustes.
- **Escolha a aparência.** Nos Ajustes, siga a aparência do Mac ou aplique o modo claro ou escuro a todas as janelas do PP.
- **13 idiomas de interface.** Foram adicionados português, alemão, russo, árabe, persa, indonésio, japonês e coreano. As interfaces em árabe e persa seguem da direita para a esquerda.
- **Gerencie atualizações.** Em Sobre o PP, veja a versão instalada, as notas e o progresso da atualização. Nos Ajustes, mude o horário da verificação diária ou desative a verificação. A instalação pede confirmação mesmo com o download automático ativado.

### 🛠 Melhorias

- O gato na barra de menus mostra bigodes quando o modo de ditado está ativo e sorri durante a gravação.
- Os comandos de tradução ficam à mão no menu. Regras de idioma, atalho de seleção, início de sessão e atualizações ficam nos Ajustes.
- Textos longos permanecem acima da tradução. Expanda a prévia de duas linhas para ler o texto completo.

### 🩹 Correções

- Ao abrir o PP várias vezes, a mesma instância principal é reutilizada.
- As definições do dicionário mantêm o tamanho enquanto a tradução local é carregada.
- A consulta se reconecta quando um app recém-aberto recusa notificações no início e aguarda dicionários que demoram a carregar. Também evita traduzir toda a seleção como uma única palavra.
- Resultados fixados continuam abertos ao iniciar outra consulta ou um ditado.

## 0.1.0

**Primeira versão pública** · Chip da Apple · macOS 27 ou posterior · Sem necessidade de conta

[**Baixar PP para Mac ↓**](https://github.com/Sigma711/pp/releases/download/v0.1.0/PP-0.1.0-macOS-arm64.dmg) · [Guia de instalação](https://github.com/Sigma711/pp#install-in-three-steps)

Abra o DMG, arraste **PP** para **Aplicativos** e abra o PP nessa pasta. O gato aparece na barra de menus. O modelo de tradução já vem no app. Esta versão tem assinatura ad hoc e não foi notarizada pela Apple.

### ✨ Novidades

- **Traduza quando precisar.** Use a consulta ou traduza um trecho copiado. São 102 opções de idiomas e sistemas de escrita.
- **Fixe um resultado.** Mantenha a tradução visível enquanto troca de app. Passe o cursor sobre textos longos para acessar uma barra de rolagem que pode ser arrastada.
- **Dite com F5.** Pressione uma vez para começar e outra para inserir o texto. Você também pode traduzi-lo antes de inserir.
- **Escolha o idioma da interface.** Inglês, chinês simplificado, chinês tradicional, espanhol e francês.
- **Atualize pelo menu do gato.** Verifique se há uma versão nova, leia as notas e escolha quando baixar e reiniciar.

### 🛠 Melhorias

- **Definições mais fáceis de ler.** Cada acepção numerada começa em uma linha separada. As pronúncias aparecem junto das traduções correspondentes.
- **Tradução de textos longos.** Cada seção pode usar um pequeno trecho das traduções anteriores como contexto. Desative a opção para traduzir as seções de forma independente.
- **Configuração mais simples.** Abra os ajustes de Acessibilidade pelo menu. O PP se reconecta quando você autoriza o acesso em até dois minutos.
- **Menos memória em repouso.** O processo de tradução é encerrado ao terminar cada seção.

### 🩹 Correções

Estes problemas foram corrigidos durante o desenvolvimento da primeira versão pública.

- Fechar um resultado cancela o trabalho pendente e impede que uma tradução antiga reabra o cartão.
- Se a seleção mudar, o PP interrompe a inserção. Você pode recuperar o texto pelo menu.
- Os bloqueios do mapeamento de teclado são liberados mesmo quando outro processo mantém temporariamente um descritor de arquivo duplicado.
- Recompilar sobre uma versão anterior do app não deixa mais arquivos antigos que invalidam a assinatura.
