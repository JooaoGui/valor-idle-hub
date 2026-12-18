# Valor Idle Hub

Aplicativo Windows com até quatro contas do Valor Idle na mesma janela. Cada conta usa seu próprio perfil em `%LOCALAPPDATA%\ValorIdleHub\conta-1` a `conta-4`.

## Abrir

O build de release com o tema preto fica em `target/visual/x86_64-pc-windows-gnu/release/`. Mantenha `WebView2Loader.dll` ao lado de `valor-idle-hub.exe`. O aplicativo precisa do Microsoft Edge WebView2 Runtime x64.

Para trocar de build, feche a versão anterior antes de abrir esta. O mesmo slot reutiliza sua pasta de perfil e retoma o login quando a sessão do jogo ainda for válida.

## Controles

- Use os atalhos de 1, 2 ou 4 painéis, ou ajuste a quantidade e as colunas na barra superior. **Foco** amplia uma conta; **Esc** volta à grade.
- Abra o menu de porcentagem de um painel para voltar, avançar, alterar o zoom ou limpar apenas a sessão correspondente.
- Para consultar os baús, abra a aba **Baús** dentro da conta e clique no resumo do hub para ver os detalhes. O resumo indica quantas contas entraram na soma. Uma aba fechada, leitura incompleta ou quantidade abreviada pelo jogo deixa aquela conta indisponível.
- No menu do painel, selecione **Proxy/IP** e informe `servidor:porta`, ou um endereço com prefixo `http://`, `https://` ou `socks5://`, sem usuário ou senha. **Aplicar proxy** recarrega a conta com a rota escolhida; **IP local** volta à conexão direta. A mudança conserva o perfil, e uma nova execução do hub sempre começa em conexão direta.
