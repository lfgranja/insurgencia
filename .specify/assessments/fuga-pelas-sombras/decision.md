# Decisão — Fuga pelas Sombras (ciclo 068)

## Ranqueamento 80/20 (impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹, denominador 3125)

Filtro eliminatório aplicado antes do placar (comportamento observável + consumidor fora dos artefatos do ciclo): BF-013 eliminado (diagnóstico); BF-001/BF-003b/BF-006/BF-009/BF-010 inelegíveis (autorização/decisão canônica).

| Candidato | I | C | Fch | E⁻¹ | R⁻¹ | Pontuação | Consumidor |
|---|--:|--:|--:|--:|--:|--:|---|
| **BF-002 Agitador W · Fuga pelas Sombras** | 4 | 3 | 3 | 3 | 3 | **324** | jogador no cliente (infiltrar-se) |
| BF-002 Camponês E · Resiliência | 3 | 3 | 3 | 3 | 2 | 162 | jogador Camponês |
| BF-004 Duas partidas Rust consecutivas | 5 | 2 | 5 | 1 | 3 | 150 | orquestrador/SWE (fechamento MVP) |
| BF-002 Intelectual Q · Discurso Inspirador | 4 | 2 | 3 | 2 | 2 | 144 | aliados/Súditos |
| BF-002 Guerreiro E · Carga de Piquete | 4 | 3 | 3 | 2 | 2 | 144 | Guerreiro + aliados empurrados |
| BF-002 Artesão R · Sabotagem Estrutural | 4 | 2 | 3 | 2 | 2 | 96 | Artesão contra estruturas |

## DoD (0.9)

1. **Comportamento:** `fuga_pelas_sombras` válida aplica 90/150 ticks conforme barricada a ≤3 m, debita 25 de Fôlego, recarga 360, quebra ao atacar/usar outra habilidade, decai por tick; recusas tipadas sem débito nem avanço de monotônicos.
2. **Consumidor:** jogador do cliente Bevy (tecla `I`, HUD `Invisível:`) + CLI headless via o mesmo token.
3. **Comandos que provam:** `./verify.sh` verde (contagem atualizada), roteiro em `.specify/validations/fuga-pelas-sombras/`.
4. **Backlog:** item BF-002 (Agitador W) passa a fechado com esta evidência.

## Veredito: go

**go** — implementar no ciclo 068 (spec `068-fuga-pelas-sombras`), com as fronteiras do `shape.md`. R6 N/A/bloqueado pela constituição v1.2.2 (sem adaptador; BF-007) — nunca simulado. Promoção `dev→main`/deploy seguem exclusivos do SWE.
