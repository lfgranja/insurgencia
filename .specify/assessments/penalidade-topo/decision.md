# Decisão enxuta — penalidade-topo (feature)

- **Slug**: penalidade-topo
- **Decided**: 2026-12-12
- Verdict: go

**Roteamento (80/20 §4 + Anexo F)**: IMPLEMENTAÇÃO de regra canônica
(GDD §8.2:369/380, §867) com consumidor nomeado (jogador/testador solo e
bots locais do 077/080, que exercitam a ilha em grupo). É a única fatia
da Fase 5 sem ação nova e sem mecânica inexistente: reaproveita
`pnjs`/desafio/hash e produz guardas reais já atacáveis; as alternativas
(Intelectual Q, Artesão R) exigiriam inventar cadência de ataque ou
integridade de estrutura. Residuais de HUD (molduras/pausa/canal-3D/
<640/<480/HiDPI) reprovados no filtro de consumidor no mesmo diagnóstico.

**Escopo**: campo `penalidade_ativa` em `DesafioAlavanca` (entra no hash);
ativação em `avancar_desafios_alavanca` quando ≥2 jogadores vivos da
mesma equipe estão a ≤4m de uma alavanca do desafio não capturado —
spawna 4 PNJs reservados (ids 101–104, posições fixas junto às alavancas,
`pv=PV_PNJ`) uma única vez (latch) e emite o sinal `penalidade_topo:<ilha>`;
na captura, extras desativados. Rótulo no feed do cliente. Fora:
despawn por saída de jogadores, segundo dobramento, raio canônico de
120m (escala de protótipo ≠ mapa), novas ações, rede, dependências.

**Sucesso**: testes no `sim` (solo=4; 2º aliado mesma equipe→8 em 1 tick;
3º aliado sem nova dobra; equipe diferente não dispara; latch após saída;
captura desativa; hash muda de forma determinística); captura headless
com debug aberto mostrando PNJs: 8 com `--bots` (líderes já estão na
vizinhança) × 4 sem; `./verify.sh` e CI verdes; ACR ≤2 rodadas.
R6 não executável (BF-007) — sem simulação. Spec em `specs/081-penalidade-topo/spec.md` (FR-081-1..4).
