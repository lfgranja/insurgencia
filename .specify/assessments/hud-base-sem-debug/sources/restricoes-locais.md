# Source axis: restrições-locais (substrato de evidência — não é decisão)

Subagente de research, somente leitura, sem veredito.

## 1. Hard × soft

**Hard (mata/bounda)**

- Constituição prevalece sobre AGENTS/prompts/docs externos; SDD ordenado,
  R1=`go`, R4 antes de R7; `analyze` read-only, `converge` append-only
  `[EV, alta — constitution.md:18-27,59-74]`. Mata: pular etapa/inventar gate.
- Determinismo primeiro (script/gate/template; saída LLM nunca roteia/valida)
  e verificação honesta (nada verde sem comando+saída; remoto=`[NV]`)
  `[EV, alta — constitution.md:7-10,40-44]`. Bounda: prova de estado HUD.
- Adaptadores/portas: domínio não chama SDK/rede/persistência concreto; IV
  veda dependência proprietária/SPOF externo `[EV, alta — :12-16,29-33]`.
  Mata: HUD acoplada a serviço concreto.
- AGENTS: pt-BR; `#![forbid(unsafe_code)]`+`deny(clippy::pedantic)`; zero
  `unwrap/expect` produção, `anyhow/async`/global/DI; erros `thiserror`
  `[EV, alta — AGENTS.md:53-55]`. Gate `./verify.sh --locked`:
  check→clippy `-D warnings`→nextest→fmt-check **por último**; `--fast`
  não é gate `[EV, alta — :30-48]`.
- Sem rede real: ADR-004 declara Lightyear, mas nenhum crate depende dele;
  sem sockets/matchmaking/lobby/5v5; não-assumir rede; não-goals sem SWE:
  regra canônica nova, migração stack/CI, rede, `dev→main`, deploy
  `[EV, alta — AGENTS.md:5-8]`. Mata rede remota (ver §4).
- Plataforma pinada: `bevy =0.20.1` features `3d,ui`
  `[EV, alta — crates/cliente/Cargo.toml:8; AGENTS.md:47]`.
- Código cliente: `DefaultPlugins` só customiza `AssetPlugin` (sem
  `WindowPlugin`) `[EV, alta — main.rs:238-243]`; câmera fixa
  `(0,760,540)→look_at ZERO` `[EV — :323-327]`; geometria `px()`/tamanhos px
  fixos; polling por frame via `ButtonInput::pressed/just_pressed` em
  sistemas `Update` encadeados `[EV — :245-287]`.

**Soft/precedentes (bounda, não mata)**

- Valores `[HIPÓTESE]`/protótipo (não cânone): `PIXELS_POR_METRO=100`,
  combate/funções `[EV, alta — lib.rs:23-27; AGENTS.md:5]`.
- Scaffolding não-canônico peers 2/3; layout/paleta/tamanhos atuais da HUD;
  `hash_curto` 12 chars; ordem `Estado>Progresso>Debug` em
  `montar_blocos_hud` `[EV, alta — main.rs:42-52, lib.rs:388-408]`.
- Atenção: painel principal multilinha + `DICA_TECLAS` única longa + debug
  ligado por padrão (`DebugAberto(true)`) ocupam tela desde o spawn
  `[EV, alta — main.rs:3211-3221,1333,1294-1310]`.

## 2. Pisos de acessibilidade × código atual

**Pisos externos** (não constam na constituição/AGENTS lidos — soft até
adoção local `[EV, alta]`):

- XAG 101 PC/VR: ≥18px @1080p, ≥36px @4K; escalar até 200% do mínimo sem
  perda; glifos idem. https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/101 — acessado 2026-12-11 `[EV, alta]`.
- XAG 102: texto padrão ≥4.5:1, grande/inativo ≥3:1, modo alto-contraste
  ≥7:1, evitar cor-sozinha. https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/102 — acessado 2026-12-11 `[EV, alta]`.
- WCAG 2.2: 1.4.1 cor-nunca-sozinha, 1.4.3 4.5:1/3:1, 1.4.4 resize 200%.
  https://www.w3.org/TR/WCAG22/ — acessado 2026-12-11 `[EV, média-alta]`.

**Status**

- Fonte base: painel recursos/debug **16px**, mapa **14px**, sincronia
  **18px**, título **20px** (`FontSize::Px`) `[EV, alta — main.rs:710,799,860,1002,1281,1298]`.
  Abaixo do piso PC 18px, exceto título/sincronia `[INF, alta]`. `Px` = px
  lógicos; pipeline multiplica por `scale_factor` (HiDPI) — registro local
  `bevy_text-0.20.1/src/text.rs:783-795` `[EV, alta]`.
- Contraste: texto claro `0.92,0.94,1.0` sobre painel
  `srgba(0.05,0.06,0.08,0.82)` plausivelmente >4.5:1 `[INF, média, não
  medido]`; `TextoEstado`/`TextoDebug` **sem fundo** sobre cena 3D variável
  `[EV, alta spawn :1277-1310]` → razão variável, não medida `[NV]`; nomes
  do mapa escuros sobre cores de ilha variadas `[NV]`. Sem modo
  alto-contraste/configurável (grep ausente) `[EV, média]`.
- Cor-nunca-sozinha: barras Vida/Fôlego têm rótulo numérico `x/max`;
  Materiais/Suprimentos numéricos; Sincronia `n/3`+`FALHOU/3/3`; mapa com
  nome+borda/tracejado `[EV, alta]`. Exceção: barra de canalização 3D sobre
  avatar (verde/vermelho congelado) sem rótulo textual próprio
  `[EV, alta — :2732-2805]`; flash âmbar de gasto é fundo-sobre-rótulo
  persistente `[EV]`.
- Resize 200%: inexistente — sem `UiScale`/`RemSize`/resolução de janela no
  cliente (grep=0) `[EV, alta]`; nós px fixos (210/300/560×400…). Capacidade
  Bevy existe e não é usada: `UiScale(f32)` default 1.0
  `[EV — registro bevy_ui-0.20.1/src/lib.rs:132-138]`;
  `FontSize::{Px,Vw,Vh,VMin,VMax,Rem}` `[EV, registro acima]`.
- AT/leitor de tela: Bevy 0.20.1 tem `AccessibilityNode/Plugin` com hooks
  p/ `Button/Label` `[EV, alta — registro bevy_a11y/bevy_ui]`; cliente usa
  `Text` direto, 0 usos de `AccessibilityNode` `[EV, média-alta]`; exposição
  runtime em AT = `[NV]`.

## 3. Venue/evidência de screenshot

- Hard: agentes sempre `--minimizado`; nunca janela normal na tela do
  operador sem pedido SE explícito `[EV, alta — AGENTS.md:46]`. PR de UI/UX:
  screenshots before/after **obrigatórias** no corpo do PR **e** versionadas
  em `docs/evidencias/<cycle>/`, com venue registrada; captura só via Xvfb
  privado, API de screenshot Bevy ou readback headless — nunca display do
  operador `[EV, alta — :49]`.
- Efeito: estados transitórios (latch sincronia, flashes por frame) exigem
  captura determinística headless/readback; tela minimizada não serve como
  prova visual legível `[INF, média]`. Helpers puros em
  `crates/cliente/src/lib.rs` são testáveis sem janela
  `[EV — AGENTS.md:23,35]`, o que sustenta prova sem GUI.

## 4. NC-3 — representabilidade de prontidão aliada (espelho local)

- Representável: `Mundo.jogadores: BTreeMap<u64,Jogador>` expõe por peer
  posição, `vida`, `funcao`, `nivel`, `materiais/suprimentos`, `folego`,
  cooldowns/ticks (`escudo_*`, `vandalismo_*`, `coleta_*`, `armadilha_*`,
  `analise_*`, `imobilizado/silenciado/gas/invisivel_ticks`), `equipe:u8`,
  alvos de canalização `[EV, alta — crates/sim/src/lib.rs:458-539,756]`;
  `sinalizadores_sincronia` idem `[EV — :788]`.
- Limite duro: cliente semeia só 3 peers locais — 1 local, 2 alvo-treino
  fixo `(2m,0)`, 3 sinalizador fixo `(0,4m)` `[EV, alta — main.rs:40-52,1312-1329]`;
  comandos vêm só do teclado local (`PEER_ID`), exceto rotação de sincronia
  1→2→3 no Espaço `[EV — :2056-2091]`; contagem de presença exclui peers 2/3
  `[EV — :2505]`; todos nascem `equipe:0` `[EV — sim:909]`.
- Conclusão de fronteira (sem veredito de opção): prontidão derivada de
  ticks/cooldowns/imobilização dos peers 2/3 é representável no espelho
  `[INF, alta]`; presença/intenção/latência de aliado remoto real é
  **não-representável** — morta pela ausência de rede/Lightyear `[EV, alta]`.
