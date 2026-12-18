# Analyze — consistência spec→plan→tasks (095, read-only)

- **FR-095-1 → plan §1 → T002/T005**: campos tipados e recusas de formato
  cobertos por teste em `contratos/tests/manifesto.rs` (JSON inválido, array,
  campo faltante, tipo errado, `protocol_version` fora de `u8`).
- **FR-095-2 → plan §1 → T002/T005**: ordem de recusa (formato → versão →
  hash bem formado → regras → igualdade) coberta por teste, inclusive hash
  malformado recusado antes da presença das regras e `None` como
  `RegrasAusentes`.
- **FR-095-3 → plan §2 → T003/T005**: `carregar_modulo` puro (closure),
  caminho de leitura com arquivo no erro e código literal estável
  (`HASH_MODULO_DIVERGENTE`) asseridos; o `sim` não faz I/O.
- **FR-095-4 → plan §3 → T004/T005**: `--modulo` aceito só na ordem
  canônica, relatório estável conferido literalmente com o `modulos/exemplo`
  versionado (hash do `regras.cfg` confere), exit 2 sem stdout nos erros.
- **Gap de artefato**: ciclo 095 herdado não tinha SDD; este conjunto o fecha
  retroativamente (spec ≥088 exige analyze/converge).
- **R6**: não executável neste alvo (BF-007) — nenhuma issue simulada.

**Veredito**: consistente; nenhum gap bloqueante.
