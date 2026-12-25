# Modo econômico opcional

Este modo reduz parte do trabalho visual e pede menor uso de memória para painéis ocultos. Ainda não existe uma medição posterior à mudança com as contas reais. Não há percentual de economia comprovado, e o preset não autoriza instalar na VPS compartilhada.

## Baseline medido no Windows

A medição completa encontrou 33 processos do hub/WebView2. Nas três amostras de cerca de 10 segundos, o commit privado foi de 3.206,2 / 3.210,0 / 3.244,6 MiB e a CPU foi de 0,39 / 0,49 / 0,49 núcleo equivalente (média aproximada 0,46 núcleo). A amostra inicial mais curta chegou a 0,96 núcleo. Não representa picos de toda a sessão.

Commit privado não é RAM física exclusiva. O working set somado pode duplicar páginas compartilhadas. Não converter os resultados do WebView2 Windows em previsão para Chromium/VNC Linux.

## Windows: ativar e voltar ao normal

O processo aberto durante o desenvolvimento foi preservado. Para testar depois, feche você mesmo todas as instâncias do hub e espere seus processos WebView2 encerrarem. Não abra dois hubs com os mesmos perfis.

No PowerShell, na pasta do projeto:

```powershell
.\iniciar-local.ps1 -Economico
```

Sem caminho explícito, essa opção seleciona somente `target/economico/valor-idle-hub-economico.exe`, acompanhado de `WebView2Loader.dll`. O artefato foi compilado separadamente; o executável já aberto não foi substituído. O `.exe` sozinho inicia em modo normal: a opção `--economico` é necessária.


Para voltar ao normal, feche o modo econômico e execute `iniciar-local.ps1` sem `-Economico`. Também pode usar a mesma compilação nova em modo normal:

```powershell
.\iniciar-local.ps1 -ExecutablePath '.\target\economico\valor-idle-hub-economico.exe'
```

Se especificar `-ExecutablePath` com `-Economico`, use uma compilação que implemente a opção; builds antigos podem ignorar argumentos desconhecidos. Não há mudança persistente de preferências do Windows ou migração dos perfis. Cookies, login e configuração de proxy seguem os mesmos caminhos e regras do hub.

O que muda:

- Preferência `prefers-reduced-motion: reduce` para o conteúdo do WebView2. A página decide como respeitá-la; animações JavaScript/canvas não são interrompidas pelo hub.
- Na página HTTPS principal de `valoridle.com.br` ou `www.valoridle.com.br`, uma folha de estilo remove sombras, blur do fundo, transições CSS e rolagem suave. Não oculta elementos nem muda texto, controles, canvas ou filtros que podem representar estados. Frames e outras origens não recebem essa folha.
- Ao ocultar painéis usando os controles de grade/foco existentes, tenta pedir memória `LOW`; ao mostrá-los novamente, restaura `NORMAL`. Com quatro painéis visíveis, todos permanecem em `NORMAL`. Runtime antigo sem essa API mantém o comportamento normal.

A API de memória é uma tentativa, não um teto nem uma reserva. Pode paginar memória para disco e causar atraso quando o painel voltar. A [Microsoft documenta esse comportamento e a continuidade dos scripts/conexões](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/icorewebview2_19). Não usamos `TrySuspend`, pausa de abas/timers, bloqueio de WebSocket, redução de isolamento ou desativação de GPU.

O ajuste cosmético pode mudar legibilidade de uma composição que dependia de sombras ou blur. Se houver problema visual, volte ao modo normal. Não há teste visual humano com o jogo na nova compilação. Também não se garante que código de uma página que dependa de eventos de transição se comporte igual; o modo é opcional e precisa desse teste manual.

Não foi imposto downsampling no Windows. [`RasterizationScale`](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/icorewebview2controller3) controla DPI/layout e não oferece, isoladamente, garantia de desenhar menos pixels preenchendo a mesma área sem distorção. Reduzir efeitos não equivale a reduzir resolução ou limitar o FPS interno do jogo.

## Linux: preset remoto

Veja a [operação do preset](../linux/README.md#preset-econômico-opcional). Ele usa tela 960×600, movimento reduzido e polling VNC a cada 125 ms, em vez de 1280×800 e 20 ms. A intenção é diminuir custo de tela/captura/transmissão; não limita timers, WebSockets, tarefas JavaScript ou o FPS interno do jogo. Os limites de memória/CPU, volumes e portas não mudam. Não há equivalente automático da API de memória WebView2 no Linux.

O switch de movimento reduzido consta no [código oficial do Chromium](https://chromium.googlesource.com/chromium/src/+/refs/tags/145.0.7587.5/ui/gfx/switches.cc). A [referência x11vnc](https://www.mankier.com/1/x11vnc) descreve `-wait` e `-defer`: o intervalo não é uma garantia exata de FPS e não controla a frequência de renderização da página.

Os testes também revelaram perda da primeira gravação de `localStorage` ao parar imediatamente um perfil recém-criado. A sequência anterior encerrava o display e os grupos de processos juntos. O runtime agora pede fechamento normal do Chromium pelo gerenciador de janelas e aguarda sua saída por até oito segundos com o display ainda disponível, antes do encerramento dos demais grupos. O teste específico falhou antes e passou depois da correção. Persistem os limites de qualquer fechamento forçado ou falha abrupta; essa mudança não torna ações pendentes duráveis por garantia.

## Comparar depois

Somente quando puder fechar o hub, compare normal e econômico um de cada vez, com as mesmas quatro contas, tamanho de janela e atividade. Espere o carregamento estabilizar e repita amostras de alguns minutos incluindo interação. Some CPU e commit privado do hub e de todos os seus processos WebView2; observe também responsividade, troca de painéis e disco/swap. Não compare diretamente números obtidos por métricas diferentes ou num ambiente com outra carga.
