# Handoff

- Objetivo: disponibilizar um ZIP pronto para usuários sem Rust.
- Alterações previstas: `.github/workflows/release-windows.yml`, README e arquivos desta task.
- Trigger principal: push de tags `v*`.
- O workflow deve compilar x64, exigir o EXE e `WebView2Loader.dll`, zipar ambos e anexar à Release.
- A validação final deve conferir o diff e orientar o autor a criar a primeira tag.
