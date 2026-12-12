# Plan — HUD consolidada dos gêneros (073)

> Nota de caminho: este arquivo vive em
> `specs/073-hud-consolidada-generos/plan.md` na worktree da feature
> (o registro acima é só para o índice do plano).

## Arquitetura (diff mínimo sobre 072, só `crates/cliente/`)

Fatias em commits sequenciais na mesma branch/PR (teto revisável por fatia):

1. **P0 integridade** — lib: `deve_armar_latch_falha` passa a armar por
   salto positivo da soma de gás fora de janela aberta (cobre same-tick e
   reabertura no mesmo batch), mantendo “expiração natural nunca arma”
   (soma só decai). Wiring: recurso `EstadoHudSincronia` troca
   `escalonada_antes` por essa regra; testes puros dos casos novos.
   Docs: higiene 072 (FR-073-2) no mesmo commit de docs.
2. **P0 leitura** — contraste: fundo escuro translúcido nos rótulos do
   mapa (texto claro sobre fundo) e cor clara única no debug; painel
   principal com `max_height` percentual e dica curta primária (completa
   só no debug); medidor/debug/mapa com `max_width` percentual onde o
   conteúdo tolera encolher sem quebrar geometria assada.
3. **Superfícies novas** — minimapa persistente (painel fluido com
   `aspect_ratio`, nós Percent reutilizando `percentual`-like mapping
   extraído para helper puro `posicao_minimapa(posicao_m) -> (f32,f32)`
   em % com clamp de mundo), marcadores mutáveis spawnados uma vez
   (self, peers, objetivo atual, nós, ponto) sincronizados por frame;
   linha de vitória no bloco Estado; feed (recurso `CursorSinais{vistos,
   ultimo_tick}` + helper puro `rotulo_evento_sinal`); slots de ação
   (6 slots genéricos spawnados uma vez, sync por campo do jogador
   local); frames dos peers do espelho (3 molduras spawnadas uma vez,
   sync por peer).
4. **Evidência** — capturas antes (já versionadas em
   `docs/evidencias/ciclo-072-hud/`, mesmo método) e depois via
   Screenshot API em display virtual; tentativa headless readback
   documentada; estados não capturáveis `[NV]` com motivo.

## Invariantes

- Sim intocado: nenhum campo novo, nenhuma mutação de `sinais` (cursor
  read-only), hash preservado — suíte do sim deve passar sem edição.
- Toda lógica nova de decisão em helpers puros da lib com testes
  (mapeamento de pontos/valores: helpers de % e rótulos, frações de
  recarga, rótulo de evento).
- Sem dependência nova; sem `UiScale` global (clamps por Percent/max
  pontuais); formatos de flash existentes mantidos exceto o latch.
- Ordem da cadeia: syncs novos antes de `atualizar_texto`; feed/slots/
  frames leem `Res<Simulacao>` imutável como os sistemas atuais.

## Verificação

- Unitários novos na lib por helper; suíte completa via `./verify.sh`.
- Capturas pareadas nos estados: inicial, sincronia aberta, escalonada,
  minimapa com marcadores, feed com evento, slots em recarga/pronta.
- ACR independente ≤2 rodadas sobre o diff total; R6 bloqueado (BF-007)
  registrado no analyze, sem simulação.
