# Converge — 080-patrulha-bots (append-only)

## 2026-12-12 — 1ª entrada (patrulha dos bots 7–10)

- Ramo estrito `peer >= 7` em `comandos_bots` (antes dos gates de líder):
  `mover` stateless rumo ao canto corrente de `(±120,±90)m` — ciclo
  `(tick/300 + peer) mod 4`, passo clampado de 0,9m pré-validado por
  `ValidacaoComandos`, guardas de imobilizado e de `mover` já enfileirado.
  Líderes 4–6 intocados (o ramo nunca emite `mover` deles — `mover` no
  `sim` zera os canais do próprio peer e cancelaria a Propaganda).
- Nota de desenho: o perímetro de ±1m da primeira versão do diagnóstico
  colidia no centro do minimapa (escala de 1160m) e foi substituído pelos
  cantos distantes antes da implementação — a captura do desenho inicial
  na cópia descartável mediu 0px de marcador visível; o desenho final
  mede 64px por marcador.
- Marcadores 7–10 no minimapa (spawn permanente com cores próprias,
  sincronização por `pos_jogadores`; peer ausente ⇒ oculto — sem
  `--bots` somem sozinhos, captura sem flag byte-idêntica à do 075).
- Prova: testes da lib (guardas, lote sem vazamento, contenção em 20
  ticks, vitória do harness de 077 intacta com hash reproduzível) +
  capturas headless sem janela com/sem `--bots`.
- `sim`/`servidor`/`contratos` intocados; nenhuma dependência nova.
- R6 (`taskstoissues`) não executável neste alvo (BF-007): registrado no
  `analyze.md`, sem simulação de issue.
- Baseline append-only: entrada de `specs/080-patrulha-bots/converge.md`
  adicionada ao `converge-append-only-baseline.json` (+1).
