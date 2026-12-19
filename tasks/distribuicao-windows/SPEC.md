# Distribuição Windows para usuários finais

## Objetivo

Permitir que uma pessoa sem Rust ou ferramentas de programação baixe um ZIP pronto do GitHub Releases e abra o `valor-idle-hub.exe`.

## Escopo

- Compilar o aplicativo Windows x64 em GitHub Actions.
- Empacotar o executável e o `WebView2Loader.dll` no mesmo ZIP.
- Publicar o ZIP automaticamente quando uma tag `v*` for enviada.
- Documentar o fluxo de publicação e instalação no README.

## Critérios de aceite

- Uma tag como `v0.1.0` inicia o workflow de release.
- O workflow falha se não conseguir encontrar o executável ou o loader.
- A Release contém `valor-idle-hub-windows-x64.zip`.
- O usuário final só precisa extrair o ZIP, instalar o WebView2 Runtime se necessário e abrir o EXE.
