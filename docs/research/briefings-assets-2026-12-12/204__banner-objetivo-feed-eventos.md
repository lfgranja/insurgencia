# 204 — Banner de objetivo + feed de eventos (toasts)

> Briefing de asset de UI do bloco 200–206. Base: `_TEMPLATE-briefing.md`, síntese
> §7 linhas 392–396 (contador de sincronia, canalização, prompt/banner/feed) e
> GDD §12.3–12.4. Tokens de toast/modal e contador de sincronia: cross-ref
> 010–024 — não duplicar; aqui o **componente banner+feed** e seu contrato de eventos.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 204__banner-objetivo-feed-eventos |
| Asset (pt-BR) | Banner de objetivo (topo-centro) + feed de eventos/toasts empilhados (canto) |
| Categoria | ui |
| Onda de criação | bloco 200–206 |
| Prioridade | P0 |
| Depende de (IDs) | 010–024 (tokens toast/banner, contador de sincronia, barra de legendas); 203 (mensagem “Canalização interrompida” entra no feed) |
| Bloqueia (IDs) | 207–218 (telas que emitem eventos); acessibilidade de áudio (legendas 010–024 espelham o feed) |
| Impacto no jogador | legibilidade (objetivo atual óbvio) + acessibilidade (todo som vira texto) |
| Esforço estimado | M — 1 banner + pilha de toasts com expiração; sem raster novo além de ícones de evento (010–024) |
| Estado no repo hoje | ausente/parcial: HUD texto corrido em `crates/cliente/src/main.rs` (síntese §7 anti-exemplo) **[EV local]**; sem banner/feed |

## 1. Objetivo e papel no jogo

- **Banner de objetivo** (topo-centro, 1 por vez): objetivo vigente da ilha/
  partida em 1 linha pt-BR (“Capture a Ilha Central”, “Defesas enfraquecidas —
  45 s”, GDD §12.3 linha 960 **[EV local]**). Nunca cobre o contador de
  sincronia central (síntese linha 392 **[EV local]**).
- **Feed de eventos** (pilha ≤4 visíveis, canto oposto ao banner): avisos curtos
  com ícone+forma+texto — ex.: “ilha preparada”, “Canalização interrompida”
  (1,5 s, GDD §12.3 linha 987 **[EV local]**), “2 ⚠ ×2” presença, sincronia
  concluída/falhada (3/3 vs. expulsão por gás, §12.3 linhas 947–950 **[EV local]**).

Se ausente: objetivo só é conhecido por fora do jogo [NV→fallback: texto na HUD];
se falhar sem feed, canalização interrompida vira “ausência de resposta” —
exatamente o que §12.3 proíbe **[EV local]** linhas 983–987.

## 2. Direção (visual/sonora/de conteúdo)

- **Forma por tipo de evento** (ícone de 010–024 + moldura): sucesso = selo
  losango; aviso = triângulo de alerta; interrupção = X; informação = círculo
  com “i” geométrico; objetivo = faixa com ponta de seta. Cor é redundante.
- **LOCKS:** banner ≤2 linhas (alinhado a XAG 104, ver §7); feed FIFO com
  expiração (sucesso/aviso 4 s, interrupção 1,5 s do GDD **[EV local]** — os 4 s
  são *proposta* deste briefing até design travar, §9); nunca rouba foco.
- **EXCLUDES:** toast com botão obrigatório no meio de combate; texto >2 linhas
  no banner; cor como único tipo; som de “fanfarra” (falha = só estalo mecânico,
  GDD linha 987 **[EV local]**).

### Matriz tipo × forma (banner e feed)

| Tipo | Forma/moldura | Ícone (010–024) | Duração* | Exemplo GDD |
|---|---|---|---|---|
| Objetivo vigente | faixa c/ ponta de seta | alvo geométrico | até trocar | “Autogestão na Ilha Central” |
| Sucesso (ilha convertida) | selo losango na borda | bandeira/punho | 4 s* | `ilha_convertida` §9.1 |
| Aviso (presença ≥2) | triângulo de alerta | “!” geométrico | enquanto ×2 | “2 ⚠ ×2” §12.3 |
| Interrupção | X diagonal | quebra geométrica | 1,5 s | “Canalização interrompida” |
| Falha de sincronia | anel quebrado | relógio rachado | 3 s* (+gás vai p/ 200) | expulsão §12.3 |
| Info de preparo | círculo tracejado→preenchido | bandeirinha | 45 s é do *estado*, toast 4 s* | “ilha preparada” §12.3 |

\* durações marcadas são **[HIPÓTESE]** deste briefing, exceto 1,5 s da
interrupção (GDD) e 0,8 s de desaparecimento da barra quebrada (GDD linha 986
**[EV local]**) — travar em §9.

## 3. Entregáveis (lista fechada)

1. `banner-objetivo` — faixa topo-centro c/ ponta de seta (código/token 010–024) + slot de texto 2 linhas.
2. `feed-pilha` — contêiner FIFO máx. 4 toasts (código; truncamento com reticências).
3. `feed-toast-molde` — 1 toast = ícone+forma+texto+tempo-restante (anel de expiração, código).
4. `feed-formas` — 6 molduras da matriz §2 por borda de token (sem PNG por tipo; ícones de 010–024).
5. `feed-anel-expiracao` — anel de contagem regressiva do toast (código, quantizado por `Changed`).
6. `banner-feed-contact-sheet` — banner + pilha nos 6 tipos × 100%/200%.

Nenhum raster novo previsto além dos ícones de 010–024.

## 4. Especificações técnicas

- **Bevy 0.20.1:** banner/feed = `Node`+`Text`+`ImageNode` (ícones 010–024);
  pilha por contêiner Flexbox (coluna, empurra os antigos); **não** é
  `Dialog`/`ModalDialog` (não captura foco nem pausa) — `Dialog` modal existe
  p/ telas (207+): “traps focus” **[EV]**
  https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/
  Widgets headless, estado externo **[EV]** mesma URL. `Val::Em/Rem` p/ escala
  **[EV]** https://docs.rs/bevy_ui/0.20.1/bevy_ui/enum.Val.html
- **Alvos/escala:** banner/feed **não interagíveis** (sem alvo; botões moram nas
  telas). Se um toast virar clicável (ex.: “dispensar”), alvo ≥24×24 CSS px **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html
  Texto ≥18 px PC / ≥26 px TV @1080p **[EV]**
  https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/101
  Contraste texto ≥4.5:1 / grande ≥3:1 **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html ;
  molduras/anel ≥3:1 **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html
- **Foco gamepad:** banner/feed **fora** da ordem de foco (não roubam, não
  recebem). WCAG 2.4.11 (focado nunca totalmente oculto **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/focus-not-obscured-minimum.html )
  ⇒ pilha de toasts fica em canto que não sobrepõe controles focáveis de
  205/206/207+ nem o centro de sincronia.
- **Eventos que dirigem:** eventos do espelho do sim viram componentes locais
  `EventoFeed{tipo,texto,expira_em_tick}` via ponte; observer insere/despawn
  toast; `Changed<ObjetivoAtual>` troca o banner. Sem polling: a pilha reage a
  inserção/remoção, e o anel de expiração a `Changed<Restante>` quantizado.
  Padrão: widget detecta inserção/substituição do componente de estado **[EV]**
  URL widgets acima. `Button`/`Activate` só se houver ação (não há) **[EV]**
  https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/struct.Button.html
- **Exceções contínuas justificadas:** (a) **anel de expiração** do toast —
  contínuo por natureza; quantizado por tick do espelho (30 Hz do sim, repo
  AGENTS **[EV local]**) via `Changed`, sem animação por frame de UI.
  (b) **banner “defesas enfraquecidas” com contagem 45→0 s** (GDD §12.3
  **[EV local]**) — número tabular atualiza por `Changed<SegundosRestantes>`;
  a *forma* (tracejado→preenchido) muda só no fim dos 45 s.

## 5. Caminho de produção

1. Greybox: banner = faixa de token com texto; feed = lista de caixas com rótulo do tipo.
2. Molduras/anel em código (tokens 010–024); ícones de evento de 010–024.
3. Catálogo fechado de textos pt-BR com missões (§12.5/GDD) — sem texto livre de IA.
4. Ligar emissores um a um (sincronia, preparo, interrupção, presença) e validar minimizado.

## 6. Licença e proveniência (ação obrigatória)

- Componente/código originais; ícones vêm de 010–024 sob a licença **daquele**
  briefing (interino CC BY 3.0/Game-Icons ou Kenney CC0 conforme o item) **[EV local]** síntese §7.2.
- Manifesto §11 + snapshot em `LICENSES/` antes da cópia **[EV local]** síntese
  §11.2; hashes **[NV]** até a integração.

## 7. Acessibilidade e localização

- Tipo por **forma** (matriz §2) + texto: WCAG 1.4.1 **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/use-of-color.html ; XAG 103
  (múltiplos canais, incl. áudio/háptico quando houver) **[EV]**
  https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/103
- **Legendas:** ≤2 linhas por vez (3 só em exceção) **[EV]**
  https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/104
  (XAG 104); emissor/direção quando for fala — barra de legendas é de 010–024,
  este feed **não** a substitui (síntese linha 396 remete a §5.2 p/ legendas **[EV local]**).
- Contraste/escala §4; 200% sem cortar (XAG 101 **[EV]** URL §4); a janela de
  5 s da sincronia **não** se estende por acessibilidade (síntese linha 404;
  GDD §12.4 **[EV local]**) — mitigação é antecipação (banner), não prazo maior.
- Localização: textos curtos pt-BR, glossar “Canalização”, “Sincronia”,
  “Autogestão” na 1ª ocorrência; DE **[NV]** (sem WCAG 2.2 DE autorizada **[EV]**
  https://www.w3.org/WAI/standards-guidelines/wcag/translations/ ).

## 8. QA — critérios de aceitação (checáveis)

- [ ] 6 tipos distinguíveis em P&B só pela forma (contato §3.6).
- [ ] Interrupção some em ~1,5 s com texto; banner nunca cobre o centro de sincronia.
- [ ] Pilha máx. 4; 5º evento descarta o mais antigo (captura datada).
- [ ] Sem foco roubado: navegar 205 só por gamepad com toasts chegando (teste manual).
- [ ] Áudio desligado ⇒ feed mantém toda a informação (GDD §12.4).
- [ ] Manifesto+licenças; cliente minimizado.

## 9. Riscos, alternativas e pendências [NV]

- **Cross-ref 010–024:** token toast/banner, contador de sincronia (anel 3
  segmentos + “N/3”) e barra de legendas definidos lá; bloco 010–018 já no disco em 12/12/2026; 019–024 pendentes **[EV local]**. Se o toast de 010–024 já
  trouxer pilha/expiração, este briefing só fixa o contrato de eventos.
- **[NV]** Durações 4 s/3 s do feed são proposta; a do GDD dura 1,5 s
  (interrupção) **[EV local]** — design de missões trava as demais.
- **[NV]** Ordem banner×sincronia×contadores em ultrawide/200%: validar layout
  *expand* 1920×1080 (síntese §7) em spike antes de travar âncoras.
- Alternativa rejeitada: banner modal/dispensável — capturaria foco no meio
  da partida e violaria 2.4.11 p/ quem navega por teclado/gamepad.
