# Spec — Penalidade de grupo ×2 da Ilha do Topo (081)

- **Feature**: 081-penalidade-topo
- **Tipo**: IMPLEMENTAÇÃO Fase 5 (GDD §8.2/§867; condição de revisão §1654 satisfeita pelo ciclo 063)
- **Base**: `origin/dev` @ `70df576` (076–080 mergeados; #120 mergeado pelo SWE em `main`)
- **Preservado**: captura solo idêntica sem segundo aliado; nenhuma ação nova; `ACOES_PERMITIDAS` inalterado.

## Requisitos

- **FR-081-1 — Latch de penalidade no desafio**: `DesafioAlavanca` ganha
  `penalidade_ativa: bool` (serializado no hash). Em
  `avancar_desafios_alavanca`, desafio não capturado ativa a penalidade na
  primeira vez que ≥2 jogadores **vivos da mesma equipe** estiverem a
  ≤4,0m (`RAIO_PRESENCA_PENALIDADE_M`, `[HIPÓTESE]` de protótipo) de
  qualquer alavanca do desafio; emite o sinal `penalidade_topo:<ilha>` uma
  única vez.
- **FR-081-2 — Guardas extras reservados**: na ativação, 4 PNJs de ids
  reservados 101–104 são inseridos ativos (`pv = PV_PNJ`) em posições
  determinísticas derivadas das alavancas (alavanca + (0,−1,2)m; o quarto
  no ponto médio das extremas + (0,−1,5)m). Nunca há segundo dobramento:
  mais aliados não criam mais guardas, e a saída dos jogadores não os
  remove (latch).
- **FR-081-3 — Desativação na captura**: ao capturar a ilha, os guardas
  extras ficam inativos (`ativo = false`, entradas preservadas) e o
  latch é liberado no tick seguinte via `avancar_desafios_alavanca`.
- **FR-081-4 — Superfície no cliente**: o feed rotula
  `penalidade_topo:<ilha>` como “Penalidade da Ilha do Topo: guardas
  dobrados”; a contagem de PNJs ativos (painel de debug) reflete os
  extras sem nenhuma mudança de spawn no cliente.

## Fora de escopo

Raio canônico de 120m e ocupação por ilha no mapa completo; despawn ao
sair da ilha; penalidades das demais ilhas/rotas; segunda dobra (×5 do
protótipo de caixas, GDD §380); novas ações; rede; dependências.

## Aceite

1. Testes no `sim`: solo mantém 4 guardas base (nenhum extra); 2º aliado
   da mesma equipe perto das alavancas ativa 101–104 em 1 tick com sinal;
   3º aliado não dobra de novo; equipe diferente não dispara; latch
   persiste após a saída; captura desativa os extras.
2. Captura headless sem janela com `--bots` e debug aberto: PNJs ativos
   8 (líderes já estão na vizinhança das alavancas) × 4 antes;
   sem flag também 8 (local + dummy já são 2 aliados).
3. `./verify.sh` verde local e CI verde no head exato; ACR ≤2 rodadas.
