# Valor Idle Hub

## VPS Linux com interface no seu computador

O módulo independente [linux/](linux/README.md) executa quatro Chromium na VPS, com perfis persistentes e painel web com 1/2/4 sessões, foco e reconexão. O acesso é por túnel SSH; login e jogo continuam manuais. Consulte os requisitos, os limites e os comandos de instalação no guia antes de iniciar em uma VPS com outros serviços.

Para iniciar separadamente no Windows: [iniciar-local.ps1](iniciar-local.ps1) abre o aplicativo local; [iniciar-vps.ps1](iniciar-vps.ps1) abre somente o túnel e a interface remota, usando `VPS_HOST`, `VPS_USER`, `VPS_PORT` e `VPS_KEY_PATH`. Os perfis locais e da VPS permanecem independentes. Veja a configuração no [guia Linux](linux/README.md#duas-inicializações-no-windows).

![Ícone do Valor Idle Hub](assets/valor-idle-hub.png)

Aplicativo Windows para abrir até quatro contas do Valor Idle em uma única janela. Cada conta usa um perfil próprio do WebView2, então cookies, login e `localStorage` ficam isolados em:

```text
%LOCALAPPDATA%\ValorIdleHub\conta-1
%LOCALAPPDATA%\ValorIdleHub\conta-2
%LOCALAPPDATA%\ValorIdleHub\conta-3
%LOCALAPPDATA%\ValorIdleHub\conta-4
```

Projeto de fã, sem ligação com a empresa do Valor Idle. O hub não joga por você: o login e as ações continuam manuais dentro de cada painel.

## Uso de CPU: FPS e Economia

O jogo desenha na frequência do monitor. Num monitor de 180 Hz com quatro contas, isso ocupou cerca de 6 núcleos num Ryzen 5 5600G. O hub limita o desenho a **30 FPS** por padrão.

- **FPS:** escolha 30, 60 ou sem limite. A troca reabre as quatro contas, mantendo o login. O limite usa a opção `--fake-vsync-rate` do Chromium, que não é documentada e pode mudar em versões futuras do WebView2. Nada é injetado no jogo, e os timers da página continuam no ritmo normal.
- **Economia:** aciona o botão "Economia" do próprio jogo em todas as contas, só nas ocultas ou em nenhuma. Nesse modo o jogo não desenha a luta, só um relatório.

Medição na tela inicial pública, uma janela de 950x500: 0,96 a 1,01 núcleo sem limite, 0,32 com 60 FPS (uma leitura) e 0,15 a 0,19 com 30 FPS. Falta medir com as contas reais.

## Status, resumo e Otimizador

- **Linha de status:** com o jogo aberto e logado, cada painel mostra fase, EXP/min, ouro e itens no lugar do endereço. Avisos aparecem na frente: conta sem salvar há mais de 3 minutos, inventário ou vagas de heróis acima de 95% e VIP acabando em menos de 24 h.
- **Resumo:** mostra as quatro contas de uma vez, inclusive as ocultas, com o ouro somado.
- **Otimizador:** abre a extensão [Otimizador para Valor Idle](https://chromewebstore.google.com/detail/otimizador-para-valor-idl/bofnbamnleojaceeaboggidnideieeio) na conta em foco, ou na primeira visível. Também está no menu de cada painel e no atalho `Alt+O`.

A extensão é de terceiros, não é oficial do jogo e não vem com o hub. Instale-a no Edge ou no Chrome deste computador; ao abrir, o hub copia a versão mais nova encontrada para `%LOCALAPPDATA%\ValorIdleHub\otimizador` e a carrega nas quatro contas.

### Tela da Economia

Com a Economia ligada, o hub troca a lista de heróis por um cartão com EXP/min, ouro, ouro por hora, fase, recorde, itens, heróis, baús e VIP, ao lado de uma imagem animada. No menu **Economia** dá para escolher um GIF, PNG, WebP ou JPG do computador (até 4 MB), voltar ao fantasminha padrão ou usar a tela original do jogo. Para uma imagem diferente em cada conta, use o menu do painel. As imagens escolhidas ficam só em `%LOCALAPPDATA%\ValorIdleHub`.

O status e o resumo só leem o save que o jogo grava no próprio navegador, mais ou menos a cada 30 segundos. Nada é enviado para fora nem alterado. O formato do save é interno do jogo e pode mudar.

## Modo econômico opcional

Uma compilação com suporte a `--economico` pode ser iniciada por `iniciar-local.ps1 -Economico`. Ela solicita movimento reduzido, simplifica efeitos cosméticos e pede menos memória apenas para painéis ocultos, sem suspender scripts ou conexões. Há também um preset econômico para Linux. Consulte [ativação, reversão, baseline e limitações](docs/MODO-ECONOMICO.md). Ainda não há economia medida com as contas reais após a mudança; feche o hub atual manualmente antes de testar a nova compilação.

## Usar uma versão pronta (recomendado)

Baixe o [ValorIdleHub-Setup-Completo.exe](https://github.com/JooaoGui/valor-idle-hub/releases/latest/download/ValorIdleHub-Setup-Completo.exe), dê dois cliques e siga as instruções. O arquivo inclui o aplicativo, a DLL e o instalador offline do WebView2, que só é executado se necessário. Depois, abra **Valor Idle Hub** pelo menu Iniciar.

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
git tag v0.2.0
git push origin v0.2.0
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

## Baús

O botão **Baús** soma os baús das contas visíveis a partir do último salvamento do jogo, sem precisar abrir nenhuma aba. Com a aba Baús aberta, a contagem é lida da tela e inclui os Baús Divinos, que não ficam no save.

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

O projeto usa Rust, `windows` e `webview2-com`. O diretório `tasks/` registra parte das decisões, testes e limitações do desenvolvimento.
