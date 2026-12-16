# Decisão enxuta — ferramentas-agricolas (feature)

- **Slug**: ferramentas-agricolas
- **Decided**: 2026-12-16
- Veredito: go

**Roteamento (80/20 §4 + Anexo F)**: IMPLEMENTAÇÃO de regra canônica
(GDD §10.5, Camponês W) com consumidor nomeado (jogador nível ≥2 no
cliente solo + CLI do servidor pelo novo token). Ciclo anterior foi
GOVERNANÇA/docs (anti-loop: este é IMPLEMENTAÇÃO). Filtro eliminatório
passa para os candidatos ranqueados; placar impacto × confiança ×
fechamento × (6−esforço) × (6−risco), escala 1–5:

| Candidato | I×C×F×(6−E)×(6−R) | Nota |
|---|---|---|
| **Ferramentas Agrícolas (Camponês W)** | 3×4×3×3×3 = **324** | lentidão (087) + cadência PNJ + proximidade a ponto de coleta (069) já existem; postura = campo novo pequeno |
| Plano Mestre (Intelectual R) | 4×3×3×2×3 = 216 | canalização cancelável + revelação + enfraquecimento permanente empilhável por ilha = superfície maior |
| Linha de Defesa (Guerreiro R) | 3×3×3×2×3 = 162 | geometria "atrás da linha" a inventar (mantido do 087) |
| Sabotagem Estrutural (Artesão R) | 4×2×3×2×3 = 144 | confiança rebaixada: o teto canônico de dano direto a Nó (§6.2) torna os 600 nominais; inoperância de Nó já decorre de `atacar_no` |
| A Revolta (Camponês R) | 4×3×3×2×2 = 144 | ciclo de vida de PNJs seguidores novo (mantido do 087) |
| Discurso Inspirador (Intelectual Q) | 4×3×2×2×3 = 144 | súditos panfletando = subsistema de comportamento novo (mantido do 087) |

**Filtrados (eliminatório — sistema inexistente)**: Oficina de Campo
(Artesão W), Escambo/Monopólio/Rotas/Boicote (Aliança Mercantil) —
recurso Ouro não existe no `sim`; Propaganda do Intelectual (W) —
sistema de visão inexistente; elites semeadas de fábrica — o GDD só
define o campo `elite` no contexto da Espalhar Rumores (§10.4), sem
semântica de semeadura (inventar regra); rede real — assess
`rede-real` = `needs-clarification` (NC-3 + spike do SWE).

**Escopo**: token `ferramentas_agricolas` (22→23), sem destino
(ação pessoal, molde Fuga), custo 10 de Fôlego, recarga de 90 ticks
(3 s), nível mínimo 2 (slot W), 1 aplicação/conjurador/tick;
`postura: Option<PosturaAgricola>` no jogador, alternando
None→Enxada→Familiaridade→Enxada; sinal
`ferramentas_agricolas:<peer>:<enxada|familiaridade>`; recusa tipada
`FerramentasEmRecarga` (+ `FolegoInsuficiente` genérico).
Enxada: `atacar_forte` aplicado inflige `lentidao_ticks=60` na
vítima jogadora; `atacar_pnj` aplicado inflige `lentidao_ticks=60`
no PNJ, cuja cadência avança 4 em cada 5 ticks enquanto lento
(determinístico). Familiaridade: no Delta (≤15 m de um Ponto de
Coleta — pontos só existem na Ilha Inferior; adaptação declarada na
linha da Resiliência/069), o limite de `mover` sobe ×1,25 e, sob
lentidão, o fator vira 0,865. `postura`, recarga e lentidão de PNJ
entram no hash. Cliente: tecla `O`, 10º slot com rótulo da postura
corrente, recarga na HUD, fileira de 10 slots recalculada. Servidor:
diff zero em produção (valida pelas listas do `sim`); contagem dos
testes CLI atualizada (23 ações; com destino permanecem 18).

**Adaptações declaradas**: postura não é bloqueada por silêncio
(troca física de ferramenta; o GDD silencia — molde das ações não
listadas em `acao_bloqueada_por_silencio`); "velocidade" do PNJ =
cadência de ataque (PNJs do protótipo não se deslocam); escopo Delta
operacionalizado por proximidade a Ponto de Coleta (o `sim` não tem
geografia de ilha para jogadores — precedente Resiliência/069);
multiplicadores de `mover` vivem na camada de validação, como a
lentidão do 087.

**Sucesso**: testes no `sim` (alternância/custo/recarga/nível,
Enxada em jogador e em PNJ com cadência, Familiaridade no Delta e
fora dele, resistência, hash/determinismo) + lib do cliente
(rótulos de postura/sinal, largura da fileira); servidor com
contagem 23 ações; captura headless antes/depois (9→10 slots, postura
no rótulo e sinal no feed); `./verify.sh` e CI verdes; ACR ≤2
rodadas. R6 não executável (BF-007). Spec em
`specs/088-ferramentas-agricolas/spec.md` (FR-088-1..6).
