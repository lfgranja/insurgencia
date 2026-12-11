# Decisão — Resiliência do Camponês (ciclo 069)

## Ranqueamento 80/20 (impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹, denominador 3125)

Filtro eliminatório antes do placar: BF-001/BF-003b/BF-006/BF-009/BF-010 inelegíveis (autorização/decisão canônica); BF-013 eliminado (diagnóstico, precedente 059); Oficina de Campo inelegível (sistema de itens inexistente).

| Candidato | I | C | Fch | E⁻¹ | R⁻¹ | Pontuação | Consumidor |
|---|--:|--:|--:|--:|--:|--:|---|
| **BF-002 Camponês E · Resiliência** | 3 | 3 | 3 | 3 | 2 | **162** | jogador coletando (vida sobe no ponto) |
| BF-004 Duas partidas Rust consecutivas | 5 | 2 | 5 | 1 | 3 | 150 | orquestrador/SWE (fechamento MVP) |
| BF-002 Intelectual Q · Discurso Inspirador | 4 | 2 | 3 | 2 | 2 | 144 | aliados/Súditos |
| BF-002 Agitador E · Espalhar Rumores | 4 | 3 | 3 | 2 | 2 | 144 | Agitador vs defensores |
| BF-002 Guerreiro E · Carga de Piquete | 4 | 3 | 3 | 2 | 2 | 144 | Guerreiro + terreno |
| BF-002 Aliança Q · Escambo | 3 | 2 | 2 | 3 | 3 | 108 | Aliança Mercantil (Ouro inexistente) |
| BF-002 Artesão R · Sabotagem Estrutural | 4 | 2 | 3 | 2 | 2 | 96 | Artesão vs estruturas |

## DoD (0.9)

1. **Comportamento:** nível ≥3 recupera 1 hp/15 ticks (base) ou 1/6 ticks a ≤4 m de ponto de coleta, até 100; gás congela; acumulador serializado no hash; sem token novo.
2. **Consumidor:** jogador no ponto de coleta do cliente (HUD `Vida:` sobe) e testes de integração do sim.
3. **Comandos que provam:** `./verify.sh` verde com a contagem observada no `analyze.md` (escopo base vs só-aura decidido por evidência), roteiro em `validations/resiliencia-campones/`.
4. **Backlog:** item BF-002 Camponês E passa a fechado.

## Veredito: go

**go** — implementar no ciclo 069 (`069-resiliencia-campones`). R6 N/A/bloqueado (constituição v1.2.2; BF-007). Promoção/deploy seguem exclusivos do SWE.
