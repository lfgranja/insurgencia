# Shape — ci-repaginacao

## Opções
- **A. Agregador com o nome protegido preservado**: `rust` vira agregador `if: always()` (`needs: [changes, rust-gate]`); `rust-gate` é o job pesado condicional; `changes` calcula domínios; `gates` continua sempre. Cache por pool de confiança (restore em PR, save só em push), full em push/schedule.
- **B. Novos contextos required** (`rust-gate`, `changes`): exigiria alterar a proteção/contextos obrigatórios — **Tier 4**, proibido ao agente.
- **C. Filtro `paths:` no trigger do workflow**: faria o check obrigatório ficar "skipping", que a proteção trata como pendente/bloqueado e pode liberar merge indevido.

## Escolha
**A**: é a única que cumpre o INBOX sem tocar em proteção. O agregador decide por `needs.<job>.result`: `success|skipped` ⇒ verde quando o pulo é legítimo (PR docs-only, `changes` ok); `failure|cancelled` ⇒ vermelho.

## Riscos e mitigação
- Falso-verde por agregador ingênuo ⇒ canário de vermelho plantado prova a falha.
- `changes` errar o domínio (arquivo sem classificação) ⇒ default `full`, e o conjunto shared é versionado no próprio script.
- Cache envenenado por PR ⇒ save só em push (pool de confiança) e sem `target/`.
