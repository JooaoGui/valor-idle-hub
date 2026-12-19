# Plano

## THINK

1. Inspecionar o build atual e confirmar que o loader WebView2 precisa acompanhar o EXE.
2. Escolher GitHub Actions em Windows para evitar que o usuário instale Rust.
3. Publicar por tag, mantendo o branch principal sem releases inesperadas.

## BUILD

1. Criar workflow `.github/workflows/release-windows.yml`.
2. Compilar com o target Windows x64 MSVC no runner oficial.
3. Localizar o `WebView2Loader.dll`, montar o ZIP e criar a Release.
4. Atualizar o README com instruções para autor e usuário.

## REVIEW

1. Verificar YAML, nomes dos artefatos e condições de trigger.
2. Conferir que o README não promete um EXE antes da primeira tag.
3. Registrar limitações: a execução do workflow precisa ser validada no GitHub.
