# Plano de implementação

## Decisão técnica

Usar Rust como host nativo Windows, com `windows` e `webview2-com`. O WebView2 usa o motor do Edge. Cada painel usa um ambiente com pasta de dados própria, para isolar o armazenamento e aplicar proxy por conta. O motor pode usar vários processos internos. O custo da renderização de quatro jogos precisa ser medido. O Servo fica como opção para avaliação separada, condicionada a compatibilidade e desempenho. [Perfis do WebView2](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/multi-profile-support) · [Bindings Rust](https://docs.rs/webview2-com/latest/webview2_com/) · [Servo](https://servo.org/)

## Ordem do BUILD

| Passo | Ação e arquivos previstos | Como verificar | Estado |
| --- | --- | --- | --- |
| 1 | Verificar Cargo, toolchain MSVC e runtime. Criar `Cargo.toml`, `src/main.rs` e `src/webview.rs` com um painel apontando para o jogo. | Abre o site, renderiza e aceita entrada. Após liberação, validar login manual e entrada no jogo. Verificar popups e fluxo de autenticação que o site oferecer. | Site e login confirmados no alvo GNU. Gameplay, popups e MSVC pendentes de validação. |
| 2 | Criar quatro controladores com perfis próprios em `src/webview.rs` e grade mínima em `src/layout.rs`. Registrar o resultado em `STATE.md`. | Entrar em contas distintas, fechar e reabrir, sair apenas de uma, conferir as demais e testar redimensionamento, foco e escala do Windows. | Quatro logins oficiais e persistência local confirmados. Persistência oficial e logout individual pendentes. |
| 3 | Implementar barra global com quantidade, presets, colunas e URL padrão. Adicionar cabeçalho por painel com navegação, status, endereço, zoom, som, limpeza e maximização em `src/ui.rs`. Guardar nomes, zoom e layout nas preferências locais. | Validar controles em cada painel. Alternar quantidade, colunas e foco sem recriar sessões. Conferir botões de voltar/avançar, atalho de retorno ao jogo e limpeza de apenas um perfil. | Implementado. Mute, presets, foco e persistência verificados localmente. Menus, navegação e limpeza aguardam validação manual. |
| 4 | Identificar a UI de baús e implementar a leitura do DOM em `src/chests.js` e a agregação em `src/chests.rs`. | Conferir números, zeros, recarga, logout, mudança de página e soma parcial. | Implementado a partir dos seletores do front público. Conferência com as contas oficiais pendente. |
| 5 | Implementar Proxy/IP, Aplicar proxy e IP local no menu avançado, reutilizando a pasta permanente por painel. | Em rede de teste, confirmar que só o painel escolhido muda de rota e que reverter preserva o perfil. | Implementado e verificado em loopback: direta → proxy → direta na Conta 1, com cookies e localStorage preservados nos quatro slots. |
| 6 | Medir o hub antigo e o novo e registrar comparação em `STATE.md`. Documentar uso e gerar executável de release. | Comparar três aberturas e uma janela de uso de 10 minutos em 4 painéis, mesma resolução, ação e escala. Registrar RAM privada, CPU média e fluidez em conexão direta e o impacto observado ao usar proxy. | Release Windows x64 e instruções prontas; comparação em sessão real pendente. |

O passo 2 é o marco de viabilidade. Uma página pública carregada não confirma que o jogo roda. Se o login rejeitar navegadores embutidos, registrar o fluxo e verificar se existe integração oficialmente suportada que devolva a sessão ao perfil correto. Se inviável, manter o hub atual disponível para o lançamento e reavaliar a arquitetura antes de avançar. Se o front não expuser uma contagem confiável, mostrar o estado indisponível e registrar o que foi observado.

O código da interface do hub e o site remoto ficam separados. A leitura de baús se restringe à origem oficial e ao DOM visível, com mensagens limitadas a quantidades e estado de leitura. O login é feito no próprio jogo e fica no perfil do WebView2.
