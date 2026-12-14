# Decisão enxuta — carga-piquete (feature)

- **Slug**: carga-piquete
- **Decided**: 2026-12-14
- Verdict: go

**Roteamento (80/20 §4 + Anexo F)**: IMPLEMENTAÇÃO de regra canônica
(GDD §10.6, Guerreiro E) com consumidor nomeado (jogador nível ≥3 no
cliente solo + CLI do servidor pelo novo token). Filtro eliminatório
passa para todos os candidatos (consumidor executável); placar
impacto × confiança × fechamento × (6−esforço) × (6−risco), escala 1–5:

| Candidato | I×C×F×(6−E)×(6−R) | Nota |
|---|---|---|
| **Carga de Piquete (Guerreiro E)** | 4×4×3×3×3 = **432** | molde Greve 086 + limite de `mover` + direção cardinal existentes |
| Sabotagem Estrutural (Artesão R) | 4×3×3×2×3 = 216 | canalização cancelável + estado inoperante em Nó = superfície maior |
| Linha de Defesa (Guerreiro R) | 3×3×3×2×3 = 162 | geometria "atrás da linha" a inventar |
| A Revolta (Camponês R) | 4×3×3×2×2 = 144 | ciclo de vida de PNJs seguidores novo |
| Discurso Inspirador (Intelectual Q) | 4×3×2×2×3 = 144 | súditos panfletando = subsistema de comportamento novo |
| Escambo (Aliança Mercantil Q) | 3×2×2×1×2 = 48 | exige recurso Ouro inexistente no `sim` |

**Escopo**: token `carga_piquete` (21→22), custo 25 de Fôlego, destino
obrigatório a ≤6 m, recarga de 360 ticks (12 s), nível mínimo 3 (slot
E), bloqueada por silêncio, 1 aplicação/conjurador/tick; conjurador
desloca-se ao destino; jogadores a ≤1,5 m do segmento são empurrados
2 m na direção do vetor e ficam lentos por 60 ticks (limite de `mover`
×0,85); sinal `carga_piquete:<peer>` no feed; `carga_recarga_ticks` e
`lentidao_ticks` no estado + hash. Cliente: tecla `X`, destino =
posição + direção de movimento pressionada normalizada ×6 m (helper
puro), slot de recarga na HUD. Servidor: diff zero em produção
(valida pela lista única).
**Adaptações declaradas**: execução instantânea (sem os 0,5 s do GDD,
molde Greve/Escudo); corredor/empurrão só sobre jogadores (PNJs fora);
sem colisão com terreno/barreiras (semântica atual do `mover`).

**Sucesso**: testes no `sim` (corredor/empurrão/lentidão/recusas/hash)
+ lib do cliente (destino puro/rótulo); servidor com contagens 22
atualizadas; captura headless nova × antes idêntico sem a ação;
`./verify.sh` e CI verdes; ACR ≤2 rodadas. R6 não executável
(BF-007). Spec em `specs/087-carga-piquete/spec.md` (FR-087-1..5).
