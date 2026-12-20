# Validate (R4) — aceite-captura-forjada (103)

**Status**: aprovado · **Data**: 2026-12-20

## Requisitos × evidência

| Requisito | Como valida | Resultado |
|---|---|---|
| FR-103-001 | construtor `novo_com_acao_forjada` + `novo` inalterado | [EV] teste novo + 11 existentes verdes |
| FR-103-002 | `ServidorRede::ilhas_capturadas()` | [EV] usado no teste |
| FR-103-003 | recusa `AlavancaForaDeAlcance` e não replicação | [EV] asserções do teste |
| FR-103-004 | neutralidade da ilha | [EV] guarda estrutural (`is_empty()`); **limitação**: mundo da fatia sem ilhas — não prova captura impedida |
| FR-103-005 | convergência dos clientes | [EV] `convergiu()` no teste |
| SC-103-005 | gate completo | [EV] `ALL STAGES OK` no head do PR |

## Aprovação

- R4 satisfeito antes de R7 (`release.md`).
- Sem mudança canônica no GDD; sem promoção/deploy.
