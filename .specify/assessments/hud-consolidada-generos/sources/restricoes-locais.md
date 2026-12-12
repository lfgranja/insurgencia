# Source axis: restrições-locais (substrato de evidência — não é decisão)

Subagente de research, somente leitura, sem veredito. Fontes `[EV, alta]`:
worktree `hud-consolidada-generos` — `AGENTS.md`,
`.specify/memory/constitution.md` v1.2.2,
`crates/cliente/{Cargo.toml,src/main.rs,src/lib.rs}`, `crates/sim/src/lib.rs`,
`verify.sh`, `specs/072-*/{spec,plan,analyze}.md`,
`docs/evidencias/ciclo-072-hud/README.md`, `.specify/memory/STATE.md`;
web só WCAG; Bevy via registry local.

## Hard (quebram gate/governança/hash ou são ausentes no stack)

- **Sem rede apesar do ADR-004:** `crates/cliente/Cargo.toml` = só
  `bevy =0.20.1 (3d,ui)` + `insurgencia-sim`; nenhum socket/Lightyear/
  matchmaking; cliente é espelho local (`Simulacao(Mundo)`, `PEER_ID=1`). `[EV]`
- **Hash/determinismo:** `sinais: VecDeque<String>` entra em `hash_estado()`
  via `serializar_sinais` (sim:3192-3229), junto de `ultima_recusa`;
  drenar/mutar `sinais` no espelho diverge do hash do `servidor` para a
  mesma sequência. `[EV; consequência INF, alta]` `sinais` é FIFO “não é
  histórico completo”, só `push_back` (8 sítios), sem cap/drain no sim; hoje
  o cliente lê apenas `sinais.len()` (debug). `[EV]`
- **Código:** todo `.rs` com `forbid(unsafe_code)`+`deny(clippy::pedantic)`;
  zero `unwrap/expect` em produção, sem `anyhow/async`/globais; pt-BR em
  nomes/docs. `[EV]`
- **Gate:** `./verify.sh` ordem fixa `check --locked → clippy -D warnings →
  nextest (fallback test --locked) → fmt --check` por último. `[EV]`
- **Governança:** constituição local vence prompt/externo; R1 `go` antes de
  avançar, R4 antes de R7; **R6/BF-007 não-executável** — parar/escalar,
  nunca simular issue/`gh`. `[EV]`
- **Venue/evidência:** PR de UI exige before/after no corpo **e** em
  `docs/evidencias/<cycle>/`; proibido abrir janela no display do operador —
  só Xvfb privado/Screenshot API/headless. `[EV]` Bug de present-mode sob
  Xvfb/X11 já registrado: estados de curta duração (falha aplicada,
  canalização ativa/interrompida, 800×600) ficaram **[NV]** visuais,
  cobertos só por testes puros (STATE ciclo-072; README:26-31). `[EV]`
- **Tamanho:** teto prático ~600 LOC revisáveis/PR (072 analyze:20 — dividir
  evidência de código); piso de 400 não localizado no worktree **[NV]**. `[EV p/ 600]`

## Soft / estado atual do código (limitam custo de qualquer consolidação)

- **Câmera fixa** `Transform(0,760,540)→look_at(ZERO)`, sem follow/zoom;
  geometria mista px-fixa (`560×400` mapa, `340px` debug, painéis
  `px(210/280)`) + `Val::Percent(38)` só no painel principal. `[EV]`
  Minimapa com `ViewportNode`/câmera extra foi **DEFER** em 072: “custo NV”. `[EV plan:43-44]`
- **Polling por frame:** cadeia `Update` de `sincronizar_*`+`atualizar_texto`
  roda todo frame; `texto_hud` reconstrói as strings (com `format!`/varredura
  dos mapas) mesmo com guarda `!=` antes do `clone_from`. Hash só é computado
  com debug aberto (precedente de custo sob demanda). `[EV]`
- **Flashes por frame vs latch por tick:** gasto de recurso `flash=15`
  frames, canalização `flash=24` frames (decremento/frame → depende do
  framerate), enquanto sincronia usa latch de 45 **ticks** (correto). `[EV]`
- **Sem escala de janela:** zero `WindowPlugin/UiScale/resolution` em
  `crates/cliente` `[EV grep]`. `UiScale` existe no `bevy_ui 0.20.1` local
  (37 `.rs` em `bevy_ui`+`bevy_window` no registry) `[EV]`, mas 072 rejeitou
  `UiScale` global: escala os painéis px-fixos e pode piorar overflow;
  reavaliar só com captura. `[EV plan:40-42]`
- **Dado disponível sem tocar o sim:** `Mundo.jogadores/pnjs/suditos/nos/
  alavancas/pontos/barreiras/pontes/armadilhas` com `posicao` em metros
  (`PIXELS_POR_METRO=100`) alimentam dots/frames a partir do espelho. `[EV]`
  O mapa atual é schematic por `%` sobre `ILHAS` da lib do cliente, não sobre
  o sim. `[EV]`

## Acessibilidade — pisos como fronteira

- **≥18px: cumprido** (8× `Px(18.0)` + título 20px, zero sub-18) `[EV grep]`;
  é o piso local FR-072-5, não WCAG.
- **Contraste ≥4.5:1 [WCAG 1.4.3 AA]:** texto principal/debug sobre painel
  translúcido ≥8,18:1 no pior caso (sobre Meio) — passa `[EV, calculado
  2026-12-12]`; **rótulos do mapa com ilha não-controlada (fator ×0,35 em
  `sincronizar_mapa`) = 1,38–1,69:1 — reprova** `[EV, calculado]`. Reuso de
  rótulo/cor do mapa em minimapa herda esse piso. `[INF, alta]`
  (Nota do orquestrador: o eixo anterior de acessibilidade calculou o debug
  a 4,29:1 sobre a Ilha Meio com α=0,78; divergência de cálculo registrada
  no research — o piso do mapa reprova em ambos.)
- **Resize 200% [WCAG 1.4.4 AA] / cor-nunca-só [1.4.1 A]:** nenhum mecanismo
  de resize/redimensionamento existe (fontes/painéis px fixos, sem
  `UiScale`) `[EV]`; cor-nunca-só está cumprido onde há forma/rótulo
  (súdito achatado, Nó rotacionado π, “INTERROMPIDA”, texto de sincronia)
  `[EV]`, mas dots/pips por cor exigem canal não-cor adicional. `[INF]`
  Narração, remapeamento e alto-contraste configurável: **ausentes e
  declarados fora de escopo** em 072. `[EV spec:49-50]`
- Web: W3C **WCAG 2.2**, Recomendação 12-dez-2024,
  https://www.w3.org/TR/WCAG22/ (acesso 2026-12-12) `[EV]`; aplicabilidade a
  jogo nativo é referência de fronteira, não norma local `[INF]`. XAG não
  consultada — nenhuma afirmação sobre ela. `[NV]`

## Persistência / NC-2 — fronteiras de factibilidade

- **Customização persistida hoje: inexistente.** Zero `fs/serde/config` em
  `crates/cliente`; estado é resource em memória (`MapaAberto(false)`,
  `DebugAberto(false)` no startup), teclas são literais `KeyCode::*`
  hardcoded (~20 sítios). `[EV]` Persistência nova exigiria trait+adaptador
  (Constituição II) e dependência fora do `Cargo.toml` atual sob `--locked`. `[EV/INF]`
- **NC-2:** prontidão de aliado **é** representável no espelho — `Jogador`
  expõe por peer `vida, folego, escudo_*, *_recarga_ticks,
  gas/imobilizado/silenciado_ticks` em `BTreeMap` `[EV]`. **Remote-dead não
  é representável:** não há campo de conexão/heartbeat/liveness em
  `Jogador/Mundo`, e os peers scaffold 2 (alvo) e 3 (sinal) são excluídos de
  contagens de presença; `vida<=0` ≠ link morto. `[EV ausência; INF alta]`
