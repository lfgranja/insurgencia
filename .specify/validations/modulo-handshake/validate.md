# Validate (R4) - modulo-handshake (142)

**Status**: aprovado - **Data**: 2026-12-24

| Requisito | Como valida | Resultado |
|---|---|---|
| FR-142-001 | `Ola` com `hash_modulo: Option<String>` + `#[serde(default)]`; `VERSAO_REDE` 2 | [EV] revisão + testes |
| FR-142-002 | `exigir_hash_modulo` + teste `handshake_de_modulo_aceita_hash_igual` | [EV] teste verde |
| FR-142-003 | teste `handshake_de_modulo_recusa_hash_divergente_ou_ausente` (id/ticks 0) | [EV] teste verde |
| FR-142-004 | `definir_hash_modulo` + envio na `Ola` + terminação na recusa | [EV] teste verde |
| FR-142-005 | suíte de rede existente sem alteração | [EV] verde |
| SC-142-002 | `./verify.sh` | [EV] ALL STAGES OK (446 passed, 1 skipped) |
| SC-142-003 | CI do ALVO no PR | [NV] até CI do head exato (evidência no PR) |

## Aprovação

- R4 satisfeito antes de R7 (`release.md`).
