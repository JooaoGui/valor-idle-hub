# Handoff

- Objetivo: disponibilizar um ZIP pronto para usuários sem Rust.
- Workflow criado em `.github/workflows/release-windows.yml`.
- Trigger principal: push de tags `v*`; `workflow_dispatch` também permite gerar o artefato sem publicar Release.
- O workflow compila x64 com MSVC no Windows runner, exige o EXE e `WebView2Loader.dll`, zipa ambos e anexa à Release.
- README explica o download em Releases e o comando `git tag v0.1.0; git push origin v0.1.0`.
- Próximo passo do autor: enviar uma tag e conferir a execução na aba Actions.
