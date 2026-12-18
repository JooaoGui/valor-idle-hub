# Handoff

- 2026-12-18, 19h55 (São Paulo). Executável de release pronto para conferência; o BUILD ainda tem validações em sessão real pendentes. Veja `STATE.md`.
- Release com visual preto em `target/visual/x86_64-pc-windows-gnu/release/valor-idle-hub.exe` com `WebView2Loader.dll` na mesma pasta. O atalho **Valor Idle Hub - Novo** aponta para ela.
- A grade anterior segue em uso. Preserve `%LOCALAPPDATA%\ValorIdleHub\conta-1` a `conta-4`; feche a versão antiga antes de abrir a nova, quando o dono puder pausar. Testes locais com dados descartáveis confirmaram soma parcial e troca de rota isolada com preservação de cookies e localStorage.
- Na próxima sessão com acesso do dono, conferir retomada dos quatro logins, contagens na aba Baús, logout e limpeza individual. Comparar contra o legado em `C:\Users\User\valor-idle-hub` no cenário de `PLAN.md`. Depois passar a REVIEW e registrar em `REVIEW.md`.
