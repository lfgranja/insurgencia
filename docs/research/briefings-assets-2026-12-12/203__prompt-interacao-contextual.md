# 203 — Prompt de interação contextual (F / canalizar)

> Briefing de asset de UI do bloco 200–206. Base: `_TEMPLATE-briefing.md`, síntese
> §7 linhas 375–378 (prompts Kenney) e 396 (“gesto ≤2 m/≤1 s”), GDD §12.2–12.3 e
> §12.5 (dica contextual ≤1 s a ≤2 m da 1ª alavanca). Ícones de tecla/prompts:
> cross-ref 010–024 — aqui só o **componente comportamental**.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 203__prompt-interacao-contextual |
| Asset (pt-BR) | Prompt de interação contextual — tecla de ação + gesto (tocar/manter) junto ao alvo interagível |
| Categoria | ui |
| Onda de criação | bloco 200–206 |
| Prioridade | P0 |
| Depende de (IDs) | 010–024 (prompts de controle Kenney CC0, keycap, barra de canalização) |
| Bloqueia (IDs) | onboarding §12.5 (sem prompt não há dica de 1 s); 207–218 telas que reusam prompt |
| Impacto no jogador | legibilidade de gameplay (próxima ação óbvia) + acessibilidade (gesto visível sem som) |
| Esforço estimado | S — composição de 2 elementos existentes (keycap+gesto); sem raster novo |
| Estado no repo hoje | existe procedural mínimo: HUD texto em `crates/cliente/src/main.rs` + comandos B/C/P/G/Q por teclado (AGENTS do repo) **[EV local]**; prompt contextual visual ausente |

## 1. Objetivo e papel no jogo

Etiqueta sobre/acima do interagível (alavanca, placa, banca, ponto de coleta)
quando o jogador local está a **≤2 m** do alvo **[EV local]** GDD §12.2 linha 917.
Mostra: keycap do dispositivo ativo (F no teclado; botão secundário no gamepad,
§12.2 tabela “console” **[SUPOSIÇÃO]** do GDD — validar com jogador) + verbo
(“Interagir”, “Canalizar — manter”, “Sinalizar”) + seta de gesto quando é
**manter pressionado** (canalização, GDD linha 918 **[EV local]**).
Critério do onboarding: “a dica contextual com o ícone de F aparece em até 1 s
quando o jogador chega a 2 m da primeira alavanca e desaparece após o primeiro
acerto” **[EV local]** GDD §12.5 linha 1019.

Se ausente: jogador tem de decorar F/manter — quebra “aprender fazendo” (§12.5).
Fallback greybox: texto “F” na HUD inferior (já existe em espírito no cliente).

## 2. Direção (visual/sonora/de conteúdo)

- **Composição fixa:** `[keycap] Verbo (gesto)` — keycap à esquerda (ícone de
  010–024, Kenney Input Prompts no interino), verbo em texto nativo pt-BR à
  direita; gesto “manter” = seta circular/anel ao redor da keycap; gesto
  “tocar” = keycap simples com ponto de contato.
- **LOCKS:** prompt nunca cobre o interagível (deslocado p/ cima-direita do
  alvo); aparece ≤1 s após entrar no raio e some ao sair/ao completar; verbo é
  sempre pt-BR (“Interagir”/“Canalizar”/“Sinalizar sincronia”), tecla é glifo.
- **EXCLUDES:** texto longo/tutorial; emoji como tecla; keycap de marca real
  (Xbox/PS são prompts genéricos de 010–024); cor como único sinal de “manter”.

### Matriz estado × forma

| Estado | Forma | Texto | Som (equivalente visual obrigatório) |
|---|---|---|---|
| Fora do raio (>2 m) | **ausente** (sem placeholder) | — | — |
| Em alcance, gesto tocar | keycap retangular simples + ponto de contato | “F — Interagir” | clique curto = texto/verbo já visível |
| Em alcance, gesto manter | keycap c/ **anel circular** ao redor + seta de retorno | “F (manter) — Canalizar” | estalo mecânico (§13) + barra de canalização (010–024) |
| Canalizando (progresso) | anel **preenchendo** em volta da keycap | verbo + “%” tabular | idem + barra |
| Interrompida | keycap c/ **X diagonal** por 0,8 s, depois some | “Canalização interrompida” (via 204) | estalo de quebra — texto em 204 (GDD §12.3, 1,5 s) **[EV local]** |
| Sem permissão/alcance errado | keycap **tracejada** esmaecida | verbo riscado? não — verbo + “— longe demais” | nenhum (visual basta) |

A barra de progresso da canalização em si é token/componente de 010–024
(síntese linha 393); aqui o anel é **espelho do gesto**, não a barra canônica.

## 3. Entregáveis (lista fechada)

1. `prompt-container` — contêiner ancorado ao alvo (posicionamento em código, offset do token).
2. `prompt-keycap` — slot de keycap do dispositivo ativo (ícone de 010–024; KB/Xbox/PS genérico).
3. `prompt-verbo` — texto nativo pt-BR (1 verbo por contexto, catálogo fechado §2).
4. `prompt-gesto-tocar` — ponto de contato sobre a keycap (código/glifo 010–024).
5. `prompt-gesto-manter` — anel + seta de retorno (SVG autoria → PNG 64 px, se não vier de 010–024).
6. `prompt-anel-progresso` — anel de preenchimento de gesto (código, 0→360°).
7. `prompt-interrompido` — X diagonal sobre a keycap (código/SVG → PNG 64 px).
8. `prompt-contact-sheet` — estados §2 a 2 m simulados × 100%/200%.

Sem raster novo além de, no máximo, anel/seta/X — e só se 010–024 não os tiver.

## 4. Especificações técnicas

- **Bevy 0.20.1:** posicionamento por contêiner ancorado ao alvo 3D projetado
  (sem pixel absoluto de tela — skill game-ui-ux: âncoras+contêineres); keycap
  como `ImageNode` (prompts rasterizados offline, síntese §0.3 **[EV local]**);
  texto `Text` nativo. Widgets headless/estado externo p/ eventuais botões de
  confirmação em telas futuras **[EV]**
  https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/
- **Alvos/escala:** prompt **não é alvo de clique** (indicação); se em variante
  futura for clicável, mínimo 24×24 CSS px **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html
  (recomendado ≥44 em 205; aqui display-only). Verbo ≥18 px PC / ≥26 px TV
  @1080p **[EV]**
  https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/101
  Contraste texto ≥4.5:1 **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html ;
  anel/keycap ≥3:1 **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html
- **Foco gamepad:** prompt não recebe foco (é espelho de contexto); o *gesto*
  real é o botão físico mapeado (§12.2). Se remapeado (GDD §12.4: tudo
  remapeável **[EV local]**), a keycap troca **sem** mudar a regra — o keycap
  em branco+texto de 010–024 cobre remapeamento (síntese linha 377 **[EV local]**).
- **Eventos que dirigem:** `Changed<AlvoEmAlcance>` (distância ≤2 m calculada
  na ponte sim→UI) + `Changed<GestoAtual>` (tocar/manter) +
  `Changed<ProgressoCanalizacao>` p/ o anel; sombras por observer. Nada de
  varredura por frame: a ponte escreve componente só quando o par
  (alvo,gesto) muda. Padrão de estado externo **[EV]** URL widgets acima.
- **Exceções contínuas justificadas:** (a) **anel de progresso** durante
  canalização — contínuo por natureza (0→100% em segundos); redesenho
  quantizado por `Changed<Progresso>` (passos de 1%/segmento da barra de
  010–024), e a barra canônica mora em 010–024, não aqui. (b) **projeção 3D→2D**
  do alvo em movimento — recálculo de posição a cada tick é geométrico, não
  estado de UI; permitido porque não lê estado de regra, só projeta.

## 5. Caminho de produção

1. Greybox: `[F]` em texto + verbo, ancorado ao alvo — provisório em código.
2. Keycaps/prompts de 010–024 (Kenney CC0 interino → originais), ao tamanho de exibição (síntese linha 377).
3. Anel/seta/X originais (Inkscape) só se 010–024 não entregar.
4. Catálogo de verbos fechado com design de missões (§12.5 onboarding) antes de ligar no cliente minimizado.

## 6. Licença e proveniência (ação obrigatória)

- Kenney Input Prompts **CC0** no interino (síntese linha 377) — sem crédito
  exigido, mas registrar fonte+hash no manifesto §11 mesmo assim **[EV local]**.
- Componente/código originais; destino final = prompts originais (010–024).
- Snapshot CC0 em `LICENSES/` + campos §11 (síntese linhas 531–534) **[EV local]**;
  **[NV]** até o download dos prompts (não inventar URL/versão aqui).

## 7. Acessibilidade e localização

- Gesto por **forma** (anel=seta de manter, ponto=tocar, X=interrompido):
  WCAG 1.4.1 **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/use-of-color.html ; XAG 103
  (texto+símbolo, cor nunca sozinha) **[EV]**
  https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/103
  Exemplo do próprio XAG 103: símbolo + palavra escrita (“new”) **[EV]** mesma URL.
- Contraste/escala §4; 200% sem perder o verbo (XAG 101 **[EV]** URL §4).
- Som de interação tem equivalente visual (verbo/anel/X): desligar áudio não
  remove informação (GDD §12.4 **[EV local]**); XAG 104 p/ falas **[EV]**
  https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/104
- Localização: verbos pt-BR glossados; keycap nunca é texto localizado (é glifo
  do dispositivo). DE **[NV]** (sem WCAG 2.2 DE autorizada **[EV]**
  https://www.w3.org/WAI/standards-guidelines/wcag/translations/ ).

## 8. QA — critérios de aceitação (checáveis)

- [ ] Aparece ≤1 s ao entrar a ≤2 m; some ao sair/completar (cronômetro em teste manual registrado).
- [ ] “Manter” legível em P&B (anel+seta), sem depender da barra de 010–024.
- [ ] Remapear F troca a keycap e mantém gesto/anel (teste GDD §12.4).
- [ ] Zero redesenho sem `Changed<AlvoEmAlcance|GestoAtual>` (log da ponte).
- [ ] Manifesto+CC0 arquivados; cliente minimizado.

## 9. Riscos, alternativas e pendências [NV]

- **Cross-ref 010–024:** keycaps/prompts Kenney, barra de canalização e token
  de keycap-em-branco definidos lá; bloco 010–018 já no disco em 12/12/2026; 019–024 pendentes **[EV local]**.
- **[NV]** Mapeamento gamepad do GDD §12.2 é **[SUPOSIÇÃO]** — keycap de
  gamepad final depende de teste com jogador (GDD linha 923 **[EV local]**).
- **[NV]** Projeção sobre o alvo vs. ponto fixo inferior-central: GDD §12.3
  põe a barra de canalização no centro inferior; o prompt sobre o alvo pode
  brigar com o contador de sincronia — nunca cobrir o centro (síntese linha 392).
- Alternativa rejeitada: prompt só em texto na HUD — perde a ligação espacial
  alvo↔ação que o onboarding §12.5 exige.
