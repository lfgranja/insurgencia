# Decisão enxuta — greve-geral (feature)

- **Slug**: greve-geral
- **Decided**: 2026-12-13
- Verdict: go

**Roteamento (80/20 §4 + Anexo F)**: IMPLEMENTAÇÃO de regra canônica
(GDD §10.4, Agitador R) com consumidor nomeado (jogador nível ≥6 no
cliente + CLI do servidor pelo novo token). Placar: impacto 4 ×
confiança 4 × fechamento 4 × esforço-inverso 3 × risco-inverso 3 = 576.
É a menor fatia restante do elenco: reaproveita molde de instantânea
(guarda de silêncio do vandalismo), cadências existentes de PNJs e
armadilhas e o feed de sinais — sem entidade, geometria ou aleatoriedade
nova. As demais exigem sistemas inexistentes (Ouro/itens, visão, attack
speed, posturas/movimento) ou semântica a inventar ("atrás" da barreira).

**Escopo**: token `greve_geral` (20→21), custo 45, destino a ≤25m,
recarga 3600t, nível 6, bloqueada por silêncio; `inoperante_ticks=180`
atribuído a PNJs ativos e armadilhas (efeito global declarado — sem
`ilha_id` no protótipo; Central intocada por construção); cadência de
PNJ e arme/duração/gatilho de armadilha congelam; `revelado_ticks=240`
no conjurador + sinal `greve_geral:<peer>` no feed; minimapa esconde
remoto invisível não revelado (helper puro). Cliente: tecla `U` (PNJ
mais próximo ≤25m) + 8º slot (fileira 680px). Servidor: diff zero em produção (testes de contagem 21/17).
Fora: torres (inexistentes), marcador 3D do revelado, mapa de rotas.

**Sucesso**: testes no `sim` (guardas/congelamento dos dois subsistemas/
retomada/revelado/hash) + lib do cliente (rótulo/helper/geometria);
regressões verdes; captura headless com `--bots` mostrando o 8º slot e o
evento no feed; `./verify.sh` e CI verdes; ACR ≤2 rodadas. R6 não
executável (BF-007). Spec em `specs/086-greve-geral/spec.md` (FR-086-1..5).
