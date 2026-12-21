# Validate (R4) - captura-cliente (126)

**Status**: aprovado - **Data**: 2026-12-21

| Requisito | Como valida | Resultado |
|---|---|---|
| FR-126-001 | testes de parse + execução real | [EV] ver evidence |
| FR-126-002 | PNG gravado e saída 0 | [EV] ver evidence |
| FR-126-003 | timeout revisado no código | [EV] caminho de erro sem gravação |
| FR-126-004 | testes de parse rejeitam inválidos | [EV] lib tests |
| FR-126-005 | suíte existente inalterada | [EV] nextest do workspace |
| SC-126-001 | inspeção do PNG | [EV] docs/evidencias/ciclo-126-captura/cliente-conectado.png |
| SC-126-002 | `test(captura)` | [EV] lib tests |
| SC-126-003 | CI do ALVO | [NV] até o run remoto |

## Aprovação

- R4 satisfeito antes de R7 (`release.md`).
