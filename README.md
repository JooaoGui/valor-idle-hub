# Valor Idle Hub

![Ícone do Valor Idle Hub](assets/valor-idle-hub.png)

Aplicativo Windows para abrir até quatro contas do Valor Idle em uma única janela. Cada conta usa um perfil próprio do WebView2, então cookies, login e `localStorage` ficam isolados em:

```text
%LOCALAPPDATA%\ValorIdleHub\conta-1
%LOCALAPPDATA%\ValorIdleHub\conta-2
%LOCALAPPDATA%\ValorIdleHub\conta-3
%LOCALAPPDATA%\ValorIdleHub\conta-4
```

O hub não automatiza o jogo: o login e as ações continuam manuais dentro de cada painel.

## Usar uma versão pronta (recomendado)

Baixe o [ValorIdleHub-Setup-Completo.exe](https://github.com/JooaoGui/valor-idle-hub/releases/download/v0.1.0/ValorIdleHub-Setup-Completo.exe), dê dois cliques e siga as instruções. O arquivo inclui o aplicativo, a DLL e o instalador offline do WebView2, que só é executado se necessário. Depois, abra **Valor Idle Hub** pelo menu Iniciar.

### Versão portátil em ZIP

Se você só quer usar o aplicativo, não precisa instalar Rust nem abrir o PowerShell para compilar:

1. Abra a aba [Releases](https://github.com/JooaoGui/valor-idle-hub/releases).
2. Baixe `valor-idle-hub-windows-x64.zip` na versão mais recente.
3. Extraia o ZIP inteiro para uma pasta.
4. Abra `valor-idle-hub.exe`.

O `WebView2Loader.dll` já vem no ZIP e deve permanecer na mesma pasta do executável. O Windows 10/11 também precisa do [Microsoft Edge WebView2 Runtime x64](https://developer.microsoft.com/en-us/microsoft-edge/webview2/). Se ainda não houver uma Release publicada, o autor precisa criar a primeira tag conforme a seção abaixo.

## Publicar uma nova versão (autor)

Depois de enviar o código para o GitHub, crie uma tag de versão e envie-a:

```powershell
git tag v0.1.0
git push origin v0.1.0
```

O GitHub Actions compila o aplicativo em um Windows x64, cria o ZIP e anexa o arquivo automaticamente à Release. O andamento fica na aba **Actions**.

## Requisitos

- Windows 10 ou 11
- Microsoft Edge WebView2 Runtime x64 instalado
- Rust com o alvo `x86_64-pc-windows-gnu`
- Toolchain GNU/LLD compatível para compilar a versão Windows

## Compilar e abrir

No PowerShell:

```powershell
git clone https://github.com/JooaoGui/valor-idle-hub.git
cd valor-idle-hub

rustup toolchain install stable-x86_64-pc-windows-gnu
rustup target add x86_64-pc-windows-gnu --toolchain stable-x86_64-pc-windows-gnu

cargo +stable-x86_64-pc-windows-gnu build --locked --release `
  --target x86_64-pc-windows-gnu --target-dir target/visual

cd target/visual/x86_64-pc-windows-gnu/release
.\valor-idle-hub.exe
```

O `WebView2Loader.dll` precisa ficar na mesma pasta do executável. O build normalmente o coloca junto automaticamente; se não estiver lá, copie a DLL x64 antes de abrir o programa.

Para recompilar depois de atualizar o código, feche o hub e repita o comando `cargo build`.

## Primeiro uso

1. Abra `valor-idle-hub.exe`.
2. Escolha a quantidade de painéis: 1, 2 ou 4.
3. Faça login manualmente em cada painel com a conta correspondente.
4. Feche e abra o hub quando quiser; cada slot tenta retomar sua própria sessão.
5. Se precisar trocar de conta, use o menu do painel para limpar somente aquele perfil.

Não apague as pastas `conta-1` a `conta-4` se quiser preservar os logins salvos.

## Controles

- **1 painel / 2 painéis / 4 painéis:** altera a quantidade de contas visíveis.
- **Colunas:** escolhe a organização da grade.
- **Foco:** amplia um painel; `Esc` volta para a grade.
- **Voltar, avançar e recarregar:** controla apenas o painel escolhido.
- **Som:** silencia ou reativa um painel.
- **Zoom:** ajusta o tamanho do conteúdo do painel.
- **Limpar:** apaga a sessão somente da conta selecionada, depois de confirmação.
- **Voltar ao jogo:** retorna o painel para a página oficial do Valor Idle.

## Proxy/IP por conta

1. Abra o menu do painel.
2. Escolha **Proxy/IP**.
3. Informe um endereço como `servidor:porta`, `http://servidor:porta`, `https://servidor:porta` ou `socks5://servidor:porta`.
4. Clique em **Aplicar proxy**.
5. Para voltar à conexão direta, escolha **IP local**.

A rota muda somente para o painel escolhido e o perfil é preservado. O hub inicia novas execuções em conexão direta. Usuário e senha de proxy não são aceitos no campo.

## Baús e resumo

Abra a aba **Baús** dentro de cada conta. O resumo do hub informa quantas contas entraram no cálculo. Uma conta pode ficar indisponível se a aba estiver fechada, a leitura estiver incompleta ou o jogo mostrar uma quantidade abreviada.

## Dados locais e solução de problemas

- **Sessão perdida:** confirme que o WebView2 Runtime está instalado e que você não apagou `%LOCALAPPDATA%\ValorIdleHub`.
- **Painel em branco:** feche o processo, abra novamente e verifique a conexão com o site oficial.
- **Erro ao iniciar:** confirme que `WebView2Loader.dll` x64 está ao lado de `valor-idle-hub.exe`.
- **Proxy não conecta:** teste o endereço sem credenciais e use o prefixo correto (`http://`, `https://` ou `socks5://`).
- **Voltar à configuração limpa:** feche o hub e faça backup antes de remover apenas a pasta da conta afetada em `%LOCALAPPDATA%\ValorIdleHub`.

## Desenvolvimento

```powershell
cargo fmt --check
cargo +stable-x86_64-pc-windows-gnu test --locked --release --target x86_64-pc-windows-gnu
```

O projeto usa Rust, `windows` e `webview2-com`. O diretório `tasks/` registra decisões, testes e limitações do desenvolvimento.
