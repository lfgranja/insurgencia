# Converge — 077-bots-locais (append-only)

## 2026-12-12 — 1ª entrada (bots locais determinísticos)

- Policy pura `comandos_bots` na lib do cliente: por bot-líder posicionado
  exatamente num Nó de Controle, `nivel >= 3` e `no_alvo.is_none()`, emite
  um único `propaganda_no` pré-validado (`seq`/`request_id` do próprio
  `Jogador` + 1). Sem estado paralelo — `no_alvo` é o registro de disparo.
- Flag opt-in `--bots`: semeia peers 4..=10 (líderes 4/5/6 nos 3 Nós,
  demais em grade fixa) e agenda as decisões antes de `avancar_simulacao`.
  Sem a flag, comportamento idêntico ao 075 (default off).
- Rótulo anti-teatro permanente `Bots locais: 7 (espelho, sem rede)` na
  HUD com a flag ativa; molduras seguem `(espelho)`.
- Prova: harness tick-a-tick da lib vence a partida local em <4000 ticks
  com `hash_estado()` idêntico em duas execuções; capturas headless sem
  janela 1280×720 sem/com bots (venue sem display).
- Fora, por desenho: rede (NC-3 do assess `rede-real` não invocada),
  paridade CLI, repertório completo de bots, molduras 4..=10.
- `sim`/`servidor`/`contratos` intocados; nenhuma dependência nova.
- R6 (`taskstoissues`) não executável neste alvo (BF-007): registrado no
  `analyze.md`, sem simulação de issue.
- Baseline append-only: entrada de `specs/077-bots-locais/converge.md`
  adicionada ao `converge-append-only-baseline.json` (+1).
