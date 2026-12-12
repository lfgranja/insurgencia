# Evidence — hud-consolidada-generos (073)

Head local: `feature/073-hud-consolidada-generos` (base `origin/dev` @
`cd7d06d` + assess cherry-pickado). Selos: `[EV]` comando+saída observados;
`[NV]` não verificado ao vivo.

| Passo | Comando/ação | Saída observada | Resultado | Captura |
|---|---|---|---|---|
| P1 | `cargo test -p insurgencia-cliente --lib` | 24 passed, incl. `latch_falha_arma_no_gas_de_remotos_e_nao_na_expiracao_natural` (same-tick), `posicao_minimapa_*`, `rotulo_evento_sinal_*`, `fracao_recarga_*` | PASS `[EV]` | — |
| P2 | Screenshot API (cópia descartável, frame 120) | Tela consolidada sem colisões a 1280×720: minimapa com nós/rótulos/marcadores, molduras P1–P3 rotuladas, slots prontos, vitória no Estado, feed `Evento: —` | PASS `[EV]` | `docs/evidencias/ciclo-073-hud/depois.png` (antes: `antes.png` = HUD 072) |
| P3 | Preset janela aberta (2 sinais) | `SINCRONIA 2/3` + texto `sinais 2/3 · 117 ticks` | PASS `[EV]` | `depois-sincronia.png` |
| P4 | Preset entrada escalonada | `SINCRONIA FALHOU` + `entrada escalonada (116 ticks); sinalizar agora atrai gás` | PASS `[EV]` | `depois-escalonada.png` |
| P5 | Preset falha aplicada (gás 90 no local) | Medidor `SINCRONIA FALHOU` + `gás aplicado na entrada escalonada` + moldura P1 `gás 87` | PASS `[EV]` visual do latch presetado; same-tick coberto pelo helper puro (P1) | `depois-falha.png` |
| P6 | Comando legítimo de construir no tile | Sim recusou (`Construindo: nao`); barra não engajou | `[NV]` visual (rótulo puro testado) | `depois-canal.png` (mostra o recusado, honestamente) |
| P7 | Push de `ilha_convertida:2` em `sinais` (cópia descartável) | Feed exibe `Evento: Ilha convertida`; cursor read-only (sim intocado, suíte sim verde no gate) | PASS `[EV]` | `depois-feed.png` |
| P8 | Mapa `M` aberto | Segmentos/controle visíveis; **fill e rótulos dos nós não renderizam** nesta captura foreground | PARTIAL `[EV]` captura / defeito `[NV]` causa | `depois-mapa.png` |
| P9 | Viewport 800×600 | Sobreposições painel×minimapa/feed/slots visíveis | FAIL documentado (limitação conhecida, fora do aceite) | `depois-inicial-800.png` |
| P10 | `./verify.sh` + CI + ACR | Local: `ALL STAGES OK`, 237 testes (head `06c89a7` e seguintes só-docs) `[EV]`; CI remoto e ACR: ver relatório do PR | PASS local `[EV]` / remoto `[NV]` até observação | PR #107 (URL no relatório) |

## §venue

Capturas com consentimento expresso do operador para primeiro plano
(computador sem uso, 2026-12-12), via Screenshot API em cópia descartável
com cenários presetados — nenhum gancho de captura no código do PR.
Tentativas anteriores sob Xvfb/X11 falharam no bug de present-mode do
Bevy 0.20.1 sem DRI3 (Vulkan e GL), documentado no ciclo 072; a via
foreground autorizada foi a que produziu frames íntegros. Oportunidade
futura: readback headless por render target reproduzível do head do PR.

## §gate

- `cargo clippy -p insurgencia-cliente --all-targets -- -D warnings` →
  `No issues found` `[EV]`.
- `cargo test -p insurgencia-cliente --lib` → 24 passed `[EV]`.
- `./verify.sh` completo → `ALL STAGES OK`, 237 tests passed `[EV]`
  (2026-12-12; sim/servidor/contratos intocados — hash preservado).
