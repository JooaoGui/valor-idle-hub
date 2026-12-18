# Estado

- 2026-12-18, 20h05 (São Paulo). O dono pediu visual simples e todo preto. Nova release em `target/visual/x86_64-pc-windows-gnu/release/valor-idle-hub.exe`, com barra e menus escuros, botões planos e fundo preto durante a carga dos painéis. O atalho **Valor Idle Hub - Novo** aponta para essa release. `cargo fmt --check`, 3 testes Rust (incluindo desenho nativo) e teste oculto em loopback de baús e proxy passaram. Validação visual com o dono ainda pendente.
- 2026-12-18, 19h55 (São Paulo). BUILD Windows x64 gerado. Escopo em SPEC.md e ordem em PLAN.md.
- Passos 1 e 2. O dono confirmou quatro logins oficiais simultâneos na grade 2×2. O teste local confirmou cookies e localStorage distintos, persistência no mesmo slot após reabrir e redimensionamento dos quatro painéis. Verificar gameplay, persistência oficial após fechar o hub, logout individual e escala do Windows.
- Passo 3 implementado. Barra global com quantidade, presets, colunas, retorno ao jogo e mute global. Cada painel tem nome editável, endereço/status, recarga, mute, foco com Esc e menu de navegação, zoom e limpeza com confirmação.
- `cargo fmt --check`, compilação Windows GNU/LLD e teste local passaram. Teste de interface confirmou mute global/individual, presets 1 e 4 e foco com Esc. Menus, navegação e limpeza individual ainda precisam de validação manual.
- Executável com controles em `target/controles/x86_64-pc-windows-gnu/debug/valor-idle-hub.exe`, com `WebView2Loader.dll` assinado na mesma pasta. A grade anterior está aberta e logada. Fechar antes de abrir a nova versão quando o dono puder. Ela reutiliza as pastas `%LOCALAPPDATA%\ValorIdleHub\conta-1` a `conta-4`. Preferências em `preferencias.txt` na raiz do app.
- Passo 4 implementado. A aba oficial Baús renderiza `#panel > .sec.bx2`, os cartões `.chest-card .bxc-n` e as pilhas `.dchests .dchest`. O chip `#acctChip` só é mostrado para usuários autenticados. Confirmado no JS público da versão `bfd29042f0`. A leitura usa o DOM visível do jogo, soma por conta e categoria, informa cobertura, rejeita abreviações e não reconta o HUD nem “Abrir todos”. O teste nativo em loopback confirmou `Baús: 6 parcial (3/4)`. Faltam comparar os valores nas contas reais, validar recarga/logout oficial e eventual item novo da UI.
- Passo 5 implementado. Direta por padrão; proxy HTTP, HTTPS ou SOCKS5 sem credenciais por painel; retorno pelo menu IP local. O WebView2 só troca as opções após o processo daquela conta sair e a pasta é reutilizada. Em loopback, conta 1 fez direta → proxy → direta; cookies e localStorage permaneceram iguais nas quatro contas.
- Passo 6: `target/x86_64-pc-windows-gnu/release/valor-idle-hub.exe` gerado com GNU/LLD, junto de `WebView2Loader.dll` x64 com assinatura válida. `cargo fmt --check`, 2 testes Rust, teste do leitor JS e teste nativo passaram. O legado de `C:\Users\User\valor-idle-hub` é o script PowerShell com quatro perfis do Edge e um painel lateral. Comparação de CPU, RAM, tempo de abertura e fluidez segue pendente: precisa de sessões reais equivalentes nos dois hubs e de uma janela em que o dono possa pausar a grade aberta.
- Ambiente local. WebView2 159.0.4402.55, SDK 10.0.26100.0 e Rust/Cargo 1.100.1. Visual Studio Build Tools incompleto. A elevação para adicionar C++ foi cancelada pelo Windows e `cargo check --locked` em MSVC ficou sem `link.exe`. O linker padrão do alvo GNU gerou `0xc0000005`. LLD funcionou.
- Teste local descartável em `target/verify_webview_storage.py`. Usa loopback, dados de teste e uma janela de teste sem ativação. Não usa os perfis oficiais.
- Testes deste build: `node tests/verify_chests.cjs`, `python -X utf8 tests/verify_route.py` e `cargo +stable-x86_64-pc-windows-gnu test --locked --release --target x86_64-pc-windows-gnu` com o ambiente abaixo. `verify_route.py` usa uma janela oculta, fixture em loopback e pastas descartáveis. O teste `verify_webview_storage.py` é histórico do build dos controles.

## Compilação de desenvolvimento que passou

```powershell
$env:Path = "$env:TEMP\valor-hub-gnu-bin;$env:USERPROFILE\.cargo\bin;$env:Path"
$sysroot = rustc +stable-x86_64-pc-windows-gnu --print sysroot
$env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = Join-Path $sysroot 'lib/rustlib/x86_64-pc-windows-gnu/bin/rust-lld.exe'
$env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS = '-C linker-flavor=ld.lld'
cargo +stable-x86_64-pc-windows-gnu build --locked --target x86_64-pc-windows-gnu --target-dir target/controles
```

Se a pasta temporária sumir, copie o `llvm-dlltool.exe` do NDK em `D:\projetos-joao\ferramentas\android-sdk\ndk\28.2.13676358\toolchains\llvm\prebuilt\windows-x86_64\bin` para `%TEMP%\valor-hub-gnu-bin\dlltool.exe`. Em outro diretório de saída, copie o loader x64 de `webview2-com-sys 0.39.1` para junto do executável.
