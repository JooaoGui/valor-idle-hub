# Estado

- THINK concluído: a distribuição será gerada em Windows pelo GitHub Actions e publicada por tag.
- BUILD concluído: `.github/workflows/release-windows.yml` compila x64, valida o EXE e o loader, cria o ZIP e publica a Release para tags `v*`.
- README atualizado com instruções separadas para usuário final e autor.
- REVIEW concluído por inspeção do workflow e dos trechos de documentação.
- Validação pendente: executar o workflow no GitHub, pois o workspace local não permitiu acesso ao clone.
