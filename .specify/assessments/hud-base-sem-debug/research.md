# Research: HUD base testável sem depender de debug

- **Slug**: hud-base-sem-debug
- **Created**: 2026-12-11
- **Evidence confidence (overall)**: medium

> Overall = **medium**: existência/contratos no código e pisos externos são
> `[EV]` alta; comportamento renderizado em janela real (legibilidade,
> escala, custo de frame) é `[NV]`/inferência e vai ao specify como métrica
> de aceite, não como premissa. Selos: `[EV]` verificado na fonte acessada ·
> `[EV-ext]` fonte web primária acessada · `[NV]` não verificado ·
> `[INF]` inferência-síntese. Mirror/`[MT]` não contam como 2ª fonte.

## Camada por eixo (pergunta decisória + responsável + destino de cada NC)

Pergunta decisória da rodada: *"que evidência separa `go` de
`kill`/`needs-clarification` para uma HUD base que permita testar sem
debug?"* Parada: saturação decisória (nenhum eixo novo mudou disposição
após os achados de código) dentro do teto de 6 eixos (5 usados; eixo
adversarial fundido em `premortem` por fonte pobre — nunca inflado).

| Eixo | Pergunta | Evidência em | Destino das NCs que alimenta |
|---|---|---|---|
| `demanda-observada` | O relato é problema observado forte o bastante? | `sources/demanda-observada.md` | NC-1 respondida (histórico) / segue `[NV]` (run exata); NC-2 respondida (código) / `[NV]` (percepção real) |
| `prior-art` | O que 070/071 e o gênero já provaram/refutaram? | `sources/prior-art.md` | NC-2: mínimo externo nomeado; legibilidade em tamanho real segue `[NV]` |
| `alternativas-e-inação` | O que cada alternativa compra/custa, incl. não fazer? | `sources/alternativas-e-inacao.md` | NC-3 respondida `[EV]` alta (sem rede ⇒ frames remotos fictícios) |
| `restrições-locais` | Quais restrições locais boundam/matan opções? | `sources/restricoes-locais.md` | NC-3 refinada: espelho local representável; remoção não |
| `premortem` | Como falha previsivelmente em teste real? | `sources/premortem.md` | Risco de NC-1/NC-2: 6 falhas já presentes no código entregue |

## Registro de claims (só as carregáveis foram verificadas)

| ID | Afirmação | Selo/confiança | Destino |
|---|---|---|---|
| CL-1 | "Não há indicador visual exceto debug" (literal) | Refutada pós-071 `[EV, high]`; verdadeira pré-070 `[EV, high]` (`demanda-observada`) | Não carrega mais a disposição como frase literal; carrega como problema redefinido (ver CL-2) |
| CL-2 | Testar hoje depende de debug/texto | Parcial `[EV, high]`: loop central legível sem F1 pós-071; auditoria completa (contadores/hash/timings) só no debug (`demanda-observada`, `alternativas`) | **Carrega**: problema = dependência residual de debug/texto como superfície primária |
| CL-3 | Texto reorganizado + marcadores ≠ HUD testável | `[EV, high]` registro interno 070 ("ZERO HUD") (`prior-art`) | Carrega: proíbe repetir 070 |
| CL-4 | Sincronia tem canais contraditórios (medidor × texto) e some no gatilho | `[EV, high]` código (`alternativas`, `premortem` — mesma família-fonte: snapshot; convergência declarada, não 2ª fonte independente) | **Carrega**: defeito presente a corrigir em qualquer opção |
| CL-5 | Convertido (Nó/súdito) e interrupção de canal são cor-só | `[EV, high]` código; regra normativa WCAG 1.4.1/GDD §12 `[EV-ext, high]` | **Carrega**: viola piso já adotado no GDD |
| CL-6 | Rótulos primários abaixo do piso de tamanho e sem resize | `[EV, high]` código (14/16px; sem `UiScale`); piso XAG 101/WCAG 1.4.4 `[EV-ext, high]` | Carrega: bounda o conceito |
| CL-7 | Prontidão de aliado remoto é representável hoje | Refutada `[EV, high]`: zero rede nos `Cargo.toml`; peers 2/3 scaffold excluídos da presença | Carrega NC-3: frames remotos fora do appetite atual |

Contrafactual aplicado: CL-1 literal falsa **não** vira `kill` global,
porque a premissa falsa não é o problema — o problema observável (CL-2,
superfície primária texto/debug) permanece evidenciado no código pós-071.

## Users & Demand

- Quem testa hoje é o operador/desenvolvedor em sessão local; o relato é
  comportamento observado ao rodar, não desejo declarado abstrato `[EV, high]`
  (`demanda-observada`). A intensidade decresce pós-071 para o loop central
  `[INF, medium-high]`, mas a auditoria de estado completa continua
  debug-dependente `[EV, high]`.
- O GDD §12.1 fixa o contrato de demanda observável: sem explicação prévia,
  responder (i) quantos aliados estão na ilha, (ii) quanto resta para a
  sincronia, (iii) o que falta para a canalização terminar
  `[EV, alta — GDD:904 via demanda-observada/restricoes]`. Cada pergunta já
  tem canal não-debug no código `[EV]`; desvio: painel sem linha de Ouro
  exigida pelo GDD §12.3 `[EV]`.

## Prior Art

- Interno: pré-070 era uma parede de 36 linhas sem marcadores `[EV]`;
  070 entregou marcadores+texto e foi refutada pelo operador como "ZERO HUD"
  `[EV]`; 071 entregou widgets em código, mas estados interativos seguem
  `[NV]` visualmente (captura idle; `depois.png` precede fixes) `[EV/NV]`
  (`prior-art`). Lição: existência em código ≠ prova de legibilidade.
- Externo (padrão mínimo provado): minimapa/timers como superfície de
  objetivo com modo básico limpo + detalhe sob demanda (Riot 25.17) e
  minimapa escalável + top-bar enxuta (Valve 7.00) `[EV-ext, high, 2 editoras]`;
  frames de time com morte/ult (LoL, Valve) `[EV-ext, high]`; cast bar
  visível-ao-agir (LoL/Dota) `[EV-ext, medium-high]`; números always-on
  rejeitados em produção MOBA (GDC 2013 Monolith) `[EV-ext, high]`.
- Never-do: esconder info decisória viva em log/menu; cor-sozinha; tamanho
  fixo sem escala menor que o necessário para ler (`prior-art` §3) `[EV-ext, high]`.

## Market & Context

- Não há "mercado" externo para este protótipo interno; o contexto é o
  custo de oportunidade de sessão de teste: hoje o testador paga conferindo
  duas superfícies duplicadas (texto × gráfico) e lendo parede de texto
  sem fundo/largura `[EV, high]` (`alternativas` A). Não fazer nada mantém
  esse custo recorrente por sessão e contradiz o princípio do próprio GDD
  §12.1 ("interface não ensina por texto longo") `[EV]`.
- O substituto vigente é o debug `F1` + texto principal — funciona para
  auditoria, mas é a dependência que o relato nomeia `[EV, high]`.

## Data & Constraints

- Plataforma pinada `bevy =0.20.1` (`3d,ui`); cliente sem janela configurada
  (`WindowPlugin` ausente), câmera fixa, geometria px fixa, polling por
  frame `[EV, alta]` (`restricoes-locais` §1). Mecanismos de escala existem
  sem uso: `UiScale`, `FontSize::Vw/Vh/Rem` no registro local `[EV, alta]`.
- Constituição/AGENTS: determinismo, gate `./verify.sh --locked` com fmt por
  último, zero `unwrap/expect` em produção, venue sem janela no display do
  operador e screenshots before/after obrigatórios (versionados) em PR de
  UI `[EV, alta]` (`restricoes-locais` §§1,3). Estados transitórios exigem
  captura headless determinística `[INF, média]`.
- Pisos externos de acessibilidade (XAG 101/102, WCAG 2.2) não constam da
  constituição lida ⇒ soft até adoção local, mas GDD §12.4 já exige
  contraste ≥4,5:1 e cor+número+forma `[EV, alta]`; código atual: 14/16px
  em rótulos, sem resize 200%, sem alto-contraste `[EV, alta]`.
- Rede: nenhum `Cargo.toml` declara rede; Lightyear só no ADR-004
  `[EV, alta]` ⇒ prontidão remota não-representável; espelho local
  representável por ticks/cooldowns dos peers scaffold `[INF, alta]`
  (`restricoes-locais` §4, `alternativas` NC-3).
- Custo por frame: `atualizar_texto` reconstrói strings + SHA-256 completo
  por frame mesmo com debug oculto `[EV, high caminho]`; custo em ms `[NV]`
  (`premortem` #7).

## Evidence Against the Idea

- A frase-motivo está literalmente superada pós-071 `[EV, high]`: construir
  "do zero" desperdiçaria widgets já entregues e repetiria o erro de
  familiaridade documentado no gênero (abaixo). A ideia só se sustenta
  **redefinida** como promoção+correção do existente, não como criação nova.
- Evidência visual do 071 é fraca: estados interativos `[NV]`, captura
  assimétrica pré-070 e `depois.png` anterior a fixes `[EV]` (`prior-art`,
  `premortem` #6). Se a legibilidade real for o gargalo, só recaptura
  pareada o prova — risco nomeado, não premissa.
- Analógicos: UI lançada exigindo meses de follow-up (Civ VII), HUD nova
  revertida por performance/função (SMITE), backlash e fixes dia-2 de HUD
  de broadcast (LoL) `[EV-ext, high/medium-high]` (`premortem`) — redesenho
  amplo sem prova visual tende a regredir.
- Custo de regressão da promoção mínima (ocultar hash/ticks atrás de `F1`
  taxa quem testa pelo debug) `[NV]` (`alternativas` B).
- Superfície completa de gênero (minimapa persistente/frames/feed) excede o
  GDD §12.3 enumerado e, sem rede, frames/feed seriam fictícios `[EV, alta]`.

## Gaps & Open Questions

- NC-1 destino: **respondida com fonte** (histórico pré/pós-070/071);
  **segue `[NV]`** a reobservação do build exato relatado — não bloqueante,
  porque o problema foi redefinido por evidência de código atual. Herdada
  no define apenas como proveniência.
- NC-2 destino: **respondida com fonte** quanto ao mínimo (3 perguntas do
  GDD + canais existentes); **segue `[NV]`** legibilidade/escala em janela
  real e minimizada — critério de aceite do specify (capturas pareadas),
  não premissa deste assess.
- NC-3 destino: **respondida com fonte** `[EV, alta]` — aliado remoto
  não-representável sem rede; espelho local representável. Frames/feed
  remotos ficam fora do appetite; frames de espelho local são opção futura.
- `[NV]` não-carregantes (risco nomeado): custo ms/frame dos widgets
  (se falso-alto, §define deve incluir gate de custo); comportamento HiDPI
  (se `scale_factor` resolver parte da escala, item de piso diminui);
  exposição a leitor de tela via `AccessibilityNode` (não testada).

## Sources

Acesso web em 2026-12-11, hosts públicos primários (allowlist do operador
para research; nenhuma URL com credencial; nenhuma buscada por redirect):

- Riot Games, League of Legends Patch 25.17 Notes — https://www.leagueoflegends.com/en-us/news/game-updates/patch-25-17-notes
- Valve, Dota 2 7.00 New HUD — https://www.dota2.com/700/hud
- League of Legends Wiki, Settings / Channel — https://wiki.leagueoflegends.com/en-us/Settings · https://wiki.leagueoflegends.com/en-us/Channel
- Monolith, Guardians of Middle-earth UI (GDC 2013 slides) — https://media.gdcvault.com/gdc2013/slides/822980Evan_Lewis_GuardiansofMiddle.pdf
- W3C, WCAG 2.2 Understanding 1.4.1 / 1.4.4 / 1.4.10 — https://www.w3.org/WAI/WCAG22/Understanding/use-of-color.html · https://www.w3.org/WAI/WCAG22/Understanding/resize-text.html
- Microsoft, Xbox Accessibility Guidelines 101 / 102 — https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/101 · https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/102
- Firaxis, Civ VII update check-ins (fev/abr 2025) — https://civilization.2k.com/civ-vii/news/civ-vii-update-check-in-feb-27/
- Bevy, Display and Visibility example / docs.rs `Val` — https://bevy.org/examples/ui-user-interface/display-and-visibility/
- Fontes locais (snapshot `origin/dev`): `crates/cliente/src/main.rs`, `crates/cliente/src/lib.rs`, `crates/sim/src/lib.rs`, `docs/GDD - Insurgência.md` §12, `.specify/assessments/hud-indicadores-visuais/`, `.specify/assessments/hud-grafica/`, `specs/071-hud-grafica/`, `docs/evidencias/ciclo-070-hud/`, `docs/evidencias/ciclo-071-hud/`, `.specify/memory/constitution.md`, `AGENTS.md`.

Disposição provisória por item (formato do decide, sem re-decidir depois):
promoção mínima + correções (debug recolhido, painel delimitado, sincronia
única, redundância não-cor, piso de legibilidade) = `ADOPT`;
superfície persistente completa e frames/feed remotos = `DEFER` (appetite/
NC-3); HUD nova do zero = `REJECT`; evidência visual pareada = `ADOPT`.
Matriz completa com V/P/D/I no `decision.md`.
