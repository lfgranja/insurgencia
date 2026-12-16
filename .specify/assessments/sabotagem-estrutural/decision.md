# Decisão enxuta — sabotagem-estrutural (feature)

- **Slug**: sabotagem-estrutural
- **Decided**: 2026-12-16
- Veredito: go

**Roteamento (80/20 §4 + Anexo F)**: IMPLEMENTAÇÃO de regra canônica
(GDD §10.3, Artesão R) com consumidor nomeado (jogador nível ≥6 no
cliente solo + CLI do servidor pelo novo token). Ciclo anterior foi
IMPLEMENTAÇÃO (088); este também é. Filtro eliminatório passa para os
candidatos ranqueados; placar impacto × confiança × fechamento ×
(6−esforço) × (6−risco), escala 1–5:

| Candidato | I×C×F×(6−E)×(6−R) | Nota |
|---|---|---|
| **Sabotagem Estrutural (Artesão R)** | 4×3×3×4×3 = **432** | molde de canalização + `NoControle.inativo_ticks` já existentes; dano respeita o teto do §6.2 |
| Plano Mestre (Intelectual R) | 4×3×3×2×3 = 216 | "revelar layout" sem névoa de guerra e debuff permanente por ilha sem associação PNJ↔ilha |
| Linha de Defesa (Guerreiro R) | 3×3×3×2×3 = 162 | geometria "atrás da linha" + aura de resistência a inventar |
| A Revolta (Camponês R) | 4×3×3×2×2 = 144 | ciclo de vida de PNJs seguidores novo |
| Discurso Inspirador (Intelectual Q) | 4×3×2×2×3 = 144 | velocidade de ataque inexistente no `sim` |

**Filtrados (eliminatório)**: Oficina de Campo, Aliança Mercantil
(sem Ouro), Propaganda do Intelectual (sem visão), elites de fábrica
(GDD sem semântica de semeadura), rede real (assess
`needs-clarification`).

**Escopo**: token `sabotagem_estrutural` (23→24), destino obrigatório
no ponto de um Nó a ≤5 m (`ALCANCE_SABOTAGEM_M`), custo 45 de Fôlego +
30 Materiais (Materiais só no completion, molde barreira), recarga de
3000 ticks (100 s), nível mínimo 6, bloqueada por silêncio, 1
aplicação/conjurador/tick. Canalização de 120 ticks (`TICKS_SABOTAGEM`)
acumulada por tick enquanto alvo válido (`sabotagem_no_alvo`,
`sabotagem_ticks` no jogador), cancelada por: mover, dano recebido,
silêncio, alvo convertido/inativo, morte ou troca de alvo. No
completion: dano ao Nó pela regra do §6.2 (mesmo cálculo de
`atacar_no`, adaptação declarada: os 600 nominais do GDD são limitados
pelo teto de dano direto do GDD §6.2) + `inativo_ticks = 240 + 1`
(8 s, `TICKS_INOPERANCIA_SABOTAGEM`). Sinal
`sabotagem_estrutural:<peer>:<id>`. Recusas tipadas:
`SabotagemEmRecarga` (nova), `DestinoInvalido`, `FolegoInsuficiente`,
`SaldoInsuficiente`. Bônus de +25% da marca em Nó **não implementado**
(a Análise do protótipo marca só PNJ — declarado). Hash cobre recarga e
canalização.
**Cliente**: tecla `Digit1` (sem letras livres no mapa atual; `R` já é
Propaganda no Nó), 11º slot `1 Sabot.` com fração de recarga (fileira
924px), rótulo do feed.
**Adaptações declaradas**: contato a 5 m sem colisão física; dano
capado pelo §6.2; sem bônus de marca; canalização em `avancar_sabotagens`
antes de `fase_skills` (molde das construções automáticas).

**Sucesso**: testes no `sim` (canalização completa, cancelamentos,
recusas, hash, determinismo) + lib do cliente (rótulo de canalização,
fileira 924px); servidor com contagem 24; captura headless antes/depois
(10→11 slots, canalização no rótulo); `./verify.sh` e CI verdes; ACR ≤2
rodadas. R6 não executável (BF-007). Spec em
`specs/089-sabotagem-estrutural/spec.md` (FR-089-1..6).
