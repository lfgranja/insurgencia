# Tasks 067 — Crítico da Ilha Meio

- [x] T001 Implementar `intentar_critico_ilha_meio` no espelho local com pré-condição de fase, sem efeito sobre winner/loot/pessoas; incluir campo em `Jogador` + serialização em `serializar_jogadores` + token em `ACOES_PERMITIDAS`.
- [x] T002 Adicionar teste de aceitação: crítico válido registra marcação/HUD e **altera `hash_estado`** (hash divergence); crítico fora de fase é rejeitado com `CodigoRecusa`; ausência de efeito em winner/loot/pessoas.
- [x] T003 Expor o estado do crítico no cliente (HUD/console) e chave(s) documentada(s).
- [x] T004 Rodar `./verify.sh` (ou gates equivalentes) e registrar evidência em `evidence.md`.
