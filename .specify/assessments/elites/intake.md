# Intake: elites semeadas (130)

**Desvios:** nenhum.

## Vozes

- **Fonte (GDD)**: defensores de elite existem e resistem à metade da confusão de `espalhar_rumores` (GDD 622/627); nenhuma quantidade é fixada.
- **Operador/SWE**: autorizou a composição canônica de elites em 2026-12-22.
- **Captura (código atual)**: `Pnj.elite: bool` existe e a mecânica de rumores já o consome (`TICKS_RUMORES_ELITE = 60`), mas nenhum seed o liga (`adicionar_pnj` fixa `elite: false`; só testes mutam manualmente). O espelho do cliente semeia 4 guardas (PNJS_INICIAIS).

## Restate neutro

Elites existem como mecânica, mas nunca são semeadas; a composição precisa ser definida e ligada de fábrica.

## NEEDS CLARIFICATION

Nenhuma (a composição foi autorizada pelo SWE).
