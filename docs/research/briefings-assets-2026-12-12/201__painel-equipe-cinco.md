# 201 — Painel de equipe (5 membros, anel de ult por preenchimento)

> Briefing de asset de UI do bloco 200–206. Base: `_TEMPLATE-briefing.md`, síntese
> §7 linhas 394–395 (“5 membros c/ anel de ult por preenchimento”) e GDD §12.
> Tokens/fontes/ícones: cross-ref 010–024 — não duplicar definições.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 201__painel-equipe-cinco |
| Asset (pt-BR) | Painel de equipe — 5 retratos/nomes com PV abreviado, estado e anel de ultimate por preenchimento |
| Categoria | ui |
| Onda de criação | bloco 200–206 |
| Prioridade | P0 |
| Depende de (IDs) | 010–024 (tokens, ícones de função/status); 200 (gramática de barra/forma) |
| Bloqueia (IDs) | 202 (marcadores de aliado no minimapa reusam cor+forma), 207–218 (HUD montado) |
| Impacto no jogador | legibilidade de gameplay (quem está onde/quanto falta p/ ult) + acessibilidade |
| Esforço estimado | M — 5 fileiras instanciadas de 1 molde; custo está na matriz de estados, não em raster novo |
| Estado no repo hoje | ausente — HUD atual é texto absoluto/polling (síntese §7) **[EV local]**; sem painel de equipe no cliente |

## 1. Objetivo e papel no jogo

Fileira vertical (ou horizontal, decisão de 010–024) com os **5 membros da
Comuna/equipe**: função (ícone 010–024), nome curto, PV abreviado (mini-barra),
estado (vivo/caído/fora de ilha/morto) e **anel de ult por preenchimento** —
o arco preenche conforme a ult carrega; ult pronta = arco fechado + selo (síntese
§7.3 linha 391: “ult maior c/ selo” p/ o slot R; aqui o anel espelha esse selo
p/ aliados). Responde à pergunta do GDD §12.1 por equipe: “quem está comigo
nesta ilha e quem já pode ultar?” — o contador de presença por ilha (§12.3,
“2 ⚠ ×2” na Rota Superior) é coordenado com este painel, mas o contador em si é
de 010–024 (não redefinir aqui).

Se ausente: jogador não sabe se aliado caiu nem se a ult do Artesão está pronta
p/ “Sabotagem Estrutural” coordenada — fallback greybox = lista de nomes em texto.

## 2. Direção (visual/sonora/de conteúdo)

- **Molde único ×5:** retrato geométrico low-poly (silhueta de cabeça/ombros por
  função, de 010–024/070–079) dentro de moldura; nome; mini-barra PV (forma de
  200); anel de ult como **arco circular** ao redor do retrato.
- **LOCKS:** ordem fixa por função do embarque; jogador local destacado por
  **mira triangular** apontando a fileira (forma), nunca só por borda colorida;
  ult carrega por preenchimento do arco (0→360°), pronta = arco fechado + selo
  losango no topo; nome nunca some (pode truncar com reticências pt-BR).
- **EXCLUDES:** foto/ilustração de pessoa real; magia (anel é instrumento de
  medição, sem brilho fantástico); texto embutido em imagem; cor de equipe como
  único diferenciador (função tem ícone próprio 010–024).

### Matriz estado × forma

| Estado do membro | Retrato/moldura (forma) | PV | Anel de ult | Rótulo |
|---|---|---|---|---|
| Vivo, em combate/colado | moldura contínua | mini-barra contínua | arco parcial (preenchimento) | nome |
| Ult pronta | moldura contínua + **selo losango** no topo do anel | idem | **arco fechado 360°** | nome + “ULT” curto |
| Caído/incapacitado | retrato **hachurado + X diagonal** | mini-barra vazia c/ X | arco congelado (não apaga) | nome + “caído” |
| Fora da ilha atual / embarque | retrato **tracejado** (silhueta vazia) | sem barra (slot “—”) | arco tracejado | nome + ilha (texto) |
| Morto/eliminado | moldura dupla tracejada + retrato apagado (cinza) | barra ausente | anel ausente | nome riscado |
| Jogador local (meta) | **mira triangular** à esquerda da fileira | idem vivo | idem | nome sublinhado |

WCAG 1.4.1 (cor nunca é o único meio) **[EV]**
https://www.w3.org/WAI/WCAG22/Understanding/use-of-color.html — cada estado
acima difere por forma (tracejado/hachura/X/selo/mira), a cor é redundante.

## 3. Entregáveis (lista fechada)

1. `equipe-fileira-molde` — molde de 1 membro (retrato+nome+mini-PV+anel), instanciado 5×.
2. `equipe-anel-ult` — arco de preenchimento 0→360° em código (segmentos de token; sem PNG por ângulo).
3. `equipe-anel-ult-pronta` — arco fechado + selo losango (SVG autoria → PNG 128 px).
4. `equipe-estado-caido` — X diagonal + hachura sobre o retrato (SVG → PNG 128 px).
5. `equipe-estado-fora` — moldura tracejada vazia (código/borda de token).
6. `equipe-mira-local` — triângulo à esquerda da fileira do jogador local (SVG → PNG 64 px marcador).
7. `equipe-painel-5` — contêiner com as 5 fileiras (9-slice 010–024).
8. `equipe-contact-sheet` — estados × escala 100%/200% p/ QA.

Raster novo limita-se a selo/X/mira; retratos e ícones de função vêm de
010–024/070–079 (cross-ref, não duplicar).

## 4. Especificações técnicas

- **Bevy 0.20.1:** molde como `Bundle`/filhos de `Node` Flexbox; anel por
  `ImageNode` fatiado ou por segmentos `Node` — widgets são headless/sem estilo
  e o estado é externo ao widget **[EV]**
  https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/
  `Button` novo (antigo deprecated) só se fileira virar focável (não é o caso,
  ver foco) **[EV]** https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/struct.Button.html
  Navegação automática por setas entre telas focáveis:
  módulo `auto_directional_navigation` de `bevy_ui` 0.20.1 **[EV]**
  https://docs.rs/bevy_ui/0.20.1/bevy_ui/
- **Alvos/escala:** fileiras **não interagíveis** (display). Texto ≥18 px PC /
  ≥26 px TV @1080p **[EV]**
  https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/101
  ; escala até 200% sem perda **[EV]** mesma URL (XAG 101).
  Contraste: texto ≥4.5:1 (grande ≥3:1) **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html ;
  bordas/anel ≥3:1 **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html
- **Foco gamepad:** painel fora da ordem de foco (display-only); **exceção**:
  se uma tela futura (207+) listar membros p/ inspeção, entra via
  `auto_directional_navigation` com foco inicial definido e anel de foco ≥3:1
  (1.4.11 acima) e nunca totalmente obscurecido (WCAG 2.4.11 **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/focus-not-obscured-minimum.html ).
- **Eventos que dirigem:** `Changed<EstadoMembro>`/`Changed<UltFracao>` por
  membro (componentes-espelho locais atualizados pela ponte sim→UI só na
  mudança); observer de inserção/substituição redesenha fileira — padrão de
  estado externo **[EV]** URL widgets §4 acima. Sem `Query` de polling/frame.
- **Exceções contínuas justificadas:** (a) anel de ult **avança continuamente**
  enquanto carrega — justificativa: grandeza temporal (mass/tempo, cf. recarga
  por tempo de §10); desenho quantizado por passo ≥1% ou por `Changed` do
  espelho, sem animação livre. (b) PV de aliado sob dano contínuo (gás): idem
  200, redesenho por `Changed`, nunca por frame.

## 5. Caminho de produção

1. Molde greybox em código (blocos + `Text`) instanciado 5×.
2. Selo/X/mira originais em Inkscape (SVG mestre) → PNG offline 128/64 px.
3. Retratos geométricos por função vindos de 010–024/070–079; sem gerar foto.
4. Arco e tracejado em código (token), validados minimizado a 100%/200%.

## 6. Licença e proveniência (ação obrigatória)

- Moldes/código originais do projeto; ícones/retratos externos só via 010–024
  com a licença **daquele** briefing (CC BY 3.0 por ícone no interino → original
  definitivo) **[EV local]** síntese §7.2.
- Manifesto §11 (campos síntese linhas 531–534) + snapshot de licença em
  `LICENSES/` **antes** da cópia **[EV local]** síntese §11.2. Hashes finais
  **[NV]** até rasterização.

## 7. Acessibilidade e localização

- Forma+número+rótulo por estado (§2); WCAG 1.4.1 **[EV]** URL §2 e XAG 103
  (múltiplos canais; cor sozinha nunca) **[EV]**
  https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/103
- Contrastes 4.5:1/3:1/7:1 **[EV]** XAG 102
  https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/102
  e 1.4.11 acima. Alto contraste troca paleta, mantém formas (síntese linha 402).
- Nomes próprios de jogador não se traduzem; rótulos de estado pt-BR
  (“caído”, “ULT”) glossados na 1ª ocorrência. Glifos pt-BR via fonte 010–024
  (auditoria **[NV]** síntese §7.1). DE: sem WCAG 2.2 autorizada localizada
  **[EV]** https://www.w3.org/WAI/standards-guidelines/wcag/translations/
  → vocabulário DE **[NV]**.
- Áudio de “ult pronta” de aliado, se houver, exige equivalente visual (selo) e
  legenda quando for fala/som do mundo (XAG 104 **[EV]**
  https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/104 );
  silenciar áudio não pode apagar informação (GDD §12.4).

## 8. QA — critérios de aceitação (checáveis)

- [ ] 5 fileiras, ordens fixas; jogador local com mira triangular em qualquer embarque.
- [ ] Ult pronta = arco 360° + selo losango (captura em escala nativa + contato 200%).
- [ ] Caído/fora/morto distinguíveis com filtro daltonismo (teste visual: formas distintas em P&B).
- [ ] Zero redesenho sem `Changed` (log de trocas = mudanças do sim).
- [ ] Manifesto+licenças arquivados (§6); cliente minimizado sem erro.

## 9. Riscos, alternativas e pendências [NV]

- **Cross-ref 010–024:** tokens (moldura 9-slice, anel), ícones de função e
  retratos geométricos definidos lá (bloco 010–018 já no disco em 12/12/2026; 019–024 pendentes **[EV local]**). Se o token de anel
  de 010–024 divergir (ex.: barra em vez de arco), este briefing perde p/ a síntese.
- **[NV]** “Fora” vs. “eliminado”: sem rede real hoje (sem networking no repo,
  AGENTS/síntese §0) — semântica final depende do protocolo (contratos) futuro;
  formas aqui são *proposta* até o sim emitir esses estados por membro.
- **[NV]** Nomes longos/truncamento e escala 200% com 5 fileiras em TV: validar
  em spike de layout (expand 1920×1080, síntese §7) antes de travar alturas.
- Alternativa rejeitada: anel só preenchido por cor sem selo — invisível p/
  daltonismo (WCAG 1.4.1) e ambíguo em “quase pronta” vs. “pronta”.
