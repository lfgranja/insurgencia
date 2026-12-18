# 013 — Tokens de UI: painéis, botões e controles base

> Briefing de asset (Insurgência, 2026-12-12). Base: síntese §7.3 e GDD §12. **[EV]** com URL; **[NV]** não verificado.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 013__tokens-ui-paineis-botoes |
| Asset (pt-BR) | Tokens de interface: painel 9-slice, botão, slider, checkbox, radio, scrollbar, tooltip, modal, toast |
| Categoria | ui / fundação |
| Onda de criação | bloco 010–024 |
| Prioridade | P0 |
| Depende de (IDs) | 001 (direção de arte), 003 (manifesto/QA), 010 (fontes de corpo) |
| Bloqueia (IDs) | 014, 015, 016, 017, 018, 022, 023, 024 |
| Impacto no jogador | legibilidade de gameplay (todo texto ganha fundo/painel; todo alvo ganha estado) |
| Esforço estimado | M — família de ~30 peças em vetor + rasterização 9-slice; desenho simples, matriz de estados grande |
| Estado no repo hoje | ausente — HUD é um único `Text` absoluto sem painel (`crates/cliente/src/main.rs:598-613`) **[EV local]** |

## 1. Objetivo e papel no jogo

É o sistema visual mínimo que substitui o anti-exemplo atual: raiz em `Text` absoluto + *polling* (leitura por quadro) por frame, sem contêineres, sem estados, sem foco navegável. A síntese §7 manda: contêineres ancorados, referência lógica 1920×1080 com política *expand* (ancorar cantos para fora), HUD dirigido por **eventos** do espelho local, widgets `bevy_ui_widgets` (sem estilo próprio — o estilo é deste ID). Sem tokens, cada painel dos briefings 014–018 inventa fundo, borda e botão próprios e a HUD volta a ser texto solto sobre o mundo 3D. Fallback greybox: retângulos `BackgroundColor`/`BorderColor` do `bevy_ui` **[EV]** — https://docs.rs/bevy_ui/0.20.1/bevy_ui/ (structs `BackgroundColor`, `BorderColor`, `BorderRadius`, `Outline`).

## 2. Direção (visual/sonora/de conteúdo)

- Linguagem: chapa fosca + filete — painel escuro translúcido com borda de 2 px e canto pequeno (raio ≤6 lógicos), sombra projetada curta, nenhum brilho "sci-fi". Comuna = quente/manual; Corporação = frio/serial fica para variantes de tela (207+), não para o token base.
- Texto sempre **sobre** painel quando sobre o mundo 3D (contraste mensurável, XAG 102 **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-102-contrast ).
- LOCKS: geometria de canto/borda idêntica entre painel, botão e modal; foco visível por **forma** (contorno duplo + deslocamento), nunca só cor; alturas de alvo idênticas em todos os estados (estado nunca muda o tamanho do alvo).
- EXCLUDES: gradiente decorativo, textura de ficção científica, botão com texto embutido na imagem (texto é `Text` vivo — WCAG 1.4.5 imagens de texto **[EV]** — https://www.w3.org/TR/WCAG22/ ), seta/ícone de fonte emoji.

## 3. Entregáveis (lista fechada)

Matriz painel (9-slice, ver §4) — cada peça em fonte SVG + PNGs nos três tamanhos de export (§4):
1. Painel padrão (reto), painel de alerta (borda dupla), painel transparente-modal (fundo 70% para modais).
2. Botão primário, botão secundário, botão destrutivo — **5 estados cada**: normal, hover (passar o mouse), foco (teclado/gamepad), pressionado, desabilitado — 15 peças.
3. Slider horizontal (trilha + polegar) nos 5 estados do polegar.
4. Checkbox (marcado/desmarcado × foco/normal/desabilitado = 6), radio (selecionado/não × foco/normal/desabilitado = 6).
5. Scrollbar (trilha, polegar, setas) — 3 peças.
6. Tooltip (caixa + haste), toast (barra lateral de aviso), separador/divisor, campo de texto (foco/erro/normal = 3).

Em todos: fonte editável em `assets/ui-src/` (SVG), export PNG RGBA, grade de contato 24/32/44 px lógicos. Soma fechada: 3 + 15 + 5 + 12 + 3 + 7 = **45 peças** nominais (contar na entrega; divergência = item faltante, não "contagem aproximada").

### Estados / foco / alvos (obrigatório em componentes)

| Peça | Estados entregues | Foco (teclado/gamepad) | Alvo mínimo |
|---|---|---|---|
| Botão (3 variantes) | normal/hover/foco/pressionado/desabilitado | contorno duplo 2+2 px + leve elevação; foco ≠ hover na forma | altura ≥44 lógicos (piso WCAG 2.5.8 = 24 CSS px **[EV]** — https://www.w3.org/TR/WCAG22/ ; desenho usa 44) |
| Slider | trilha normal/foco; polegar 5 estados | anel no polegar + trilha destacada | polegar ≥24 diâmetro, área ≥44 |
| Checkbox/radio | normal/foco/desabilitado × marcado | caixa com contorno duplo | área ≥44 (rótulo clicável junto) |
| Painel/modal | aberto/fechando (fade ≤300 ms **[EV síntese §9 motion]**) | modal prende foco (armadilha de foco com saída Esc) | — |
| Tooltip | visível sob hover **e** sob foco de teclado | aparece também com foco; some ao perder foco | não cobre o alvo focado inteiro (WCAG 1.4.13 **[EV]** — https://www.w3.org/TR/WCAG22/ ) |
| Toast | entrada/estável/saída | não rouba foco nunca | — |

Navegação: foco inicial sempre definido por tela (skill `game-ui-ux`: tela abre com um controle focado); vizinhos por `auto_directional_navigation` do `bevy_ui` 0.20.1 **[EV]** — https://docs.rs/bevy_ui/0.20.1/bevy_ui/ . O widget `Button` atual é o de `bevy_ui_widgets` (emite `Activate`; o `Button` antigo de `bevy_ui` está *deprecated* **[EV]** — https://docs.rs/bevy_ui/0.20.1/bevy_ui/widget/type.Button.html ); widgets são *headless* (sem estilo) e o estado é externo (`ValueChange`/`Activate`) **[EV]** — https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/ . Ou seja: **todo o visual deste briefing é nosso**; o comportamento vem dos widgets.

## 4. Especificações técnicas

- Runtime Bevy 0.20.1: Flexbox/Grid + `Val::Em/Rem` + `UiScale` **[EV]** — https://docs.rs/bevy_ui/0.20.1/bevy_ui/ . Referência lógica 1920×1080, política *expand*: cantos ancorados para fora, centro fixo. Sem API de *safe-area* (inset seguro) na 0.20.1 — inset manual via margem da raiz (síntese §7): **[EV síntese]**, API nativa **[NV]**.
- Imagem: `ImageNode` com `texture_atlas`, `rect` e `image_mode` **[EV]** — https://docs.rs/bevy_ui/0.20.1/bevy_ui/widget/struct.ImageNode.html . Painel 9-slice: PNG com margens de corte declaradas; o modo 9-slice (`NodeImageMode::Sliced` ou equivalente) na 0.20.1 pinada = **[NV]** até spike (síntese §13.2 lista APIs da pinada como pendentes) — alternativa comprovada: montar a borda com 9 `ImageNode`s ou usar `BackgroundColor`+`BorderColor`+`Outline` do `bevy_ui` **[EV]** — https://docs.rs/bevy_ui/0.20.1/bevy_ui/ .
- SVG é **só autoria** (sem loader SVG no runtime 0.20.1, síntese §0.3); exportar PNG RGBA 256 px (peças grandes), 128 px (botões/controles), sempre com alfa real verificado (raster QA da skill `create-game-assets`).
- Escala de texto: `RemSize` — https://docs.rs/bevy_text/0.20.1/bevy_text/ (`RemSize`/`EmSize`/`sync_font_size_to_em_size` no `bevy_ui` **[EV]** — https://docs.rs/bevy_ui/0.20.1/bevy_ui/ ). Pisos: PC 18 px, console/TV 26 px @1080p, até 200% (XAG 101 **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-101-text-display ).
- Onde entram fontes: títulos Oswald (011), corpo Noto (010), números Mono (012) — este ID define os **tamanhos/roles**, não embute fonte em imagem.

## 5. Caminho de produção

1. Desenhar a matriz no vetor (Inkscape) a partir de um painel-herói aprovado em escala nativa (skill `create-game-assets`: aprovar um alvo visual antes da família).
2. Andaime transitório: Kenney UI Pack CC0 (430 assets, tags button/panel/slider **[EV]** — https://kenney.nl/assets/ui-pack ; licença CC0 em https://kenney.nl/support ) só como *greybox* de layout — nunca como token final (estilo incompatível) e registrado como andaime no manifesto.
3. Exportar PNGs 9-slice + grade de contato; importar no cliente com `ImageNode`; ligar `Button`/`Slider`/`Checkbox`/`RadioButton`/`Scrollbar`/`Dialog` dos `bevy_ui_widgets` **[EV]** — URLs do §3.
4. Fiação por eventos (`Activate`/`ValueChange`) substituindo o polling de `atualizar_texto` — fiação é código do cliente, este briefing entrega a matriz de estados que ela consome.
5. Spike obrigatório antes do 9-slice final: modo de fatiamento da 0.20.1 (ver §4) — decidir entre 9 `ImageNode`s × sliced × borda por componentes.

## 6. Licença e proveniência (ação obrigatória)

- Final: original (Inkscape), cessão FOSS registrada no manifesto; Kenney andaime é CC0 **[EV]** — https://kenney.nl/support ("all game assets … public domain licensed (CC0)"; atribuição não requerida).
- Manifesto por arquivo com `licenca_spdx` (CC0-1.0 para o andaime; `LicenseRef-...` ou CC0 para o original, conforme a cessão), hash, autor, data, e campo `estado=greybox|final` (andaime Kenney **nunca** vira final sem troca).
- Lucide ISC (https://raw.githubusercontent.com/lucide-icons/lucide/main/LICENSE **[EV]**) pode fornecer glifos de chrome (checagens, setas, cadeado) **dentro** dos tokens — ver briefing 020; cada glifo Lucide usado entra no ledger com nome do ícone.

## 7. Acessibilidade e localização

- Contraste: texto ≥4,5:1, gráfico/contorno ≥3:1, modo alto contraste configurável 7:1 (WCAG 1.4.3/1.4.11 **[EV]** — https://www.w3.org/TR/WCAG22/ ; XAG 102 **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-102-contrast ).
- Foco não obscurado (WCAG 2.4.11 **[EV]** — https://www.w3.org/TR/WCAG22/ ): tooltip/modal nunca cobrem o controle focado inteiro.
- Alvos ≥24 CSS px (WCAG 2.5.8 **[EV]**), desenho em ≥44; espaçamento entre alvos ≥8 lógicos.
- Nenhum estado só por cor: desabilitado = dessaturado **+** cadeado/texto (XAG 103 **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-103-additional-cues ).
- pt-BR/DE: botões dimensionados pelo texto mais longo (DE costuma estourar EN/pt-BR) — contêineres dimensionam ao conteúdo, nunca largura fixa de rótulo.

## 8. QA — critérios de aceitação (checáveis)

- [ ] 45 peças nominais entregues com fonte SVG + PNG; grade de contato em escala nativa revisada.
- [ ] Cada botão navegável por teclado/gamepad com foco visível distinto de hover; foco inicial por tela demonstrado.
- [ ] Contrastes medidos (ferramenta de contraste) ≥4,5:1 texto / ≥3:1 contorno sobre os fundos da paleta (024).
- [ ] 200% de escala (`RemSize`) sem corte de conteúdo nem alvo <24 px efetivo.
- [ ] Raster QA: alfa real, sem fundo cozido, sem borda cortada no 9-slice em 3 tamanhos.
- [ ] andaime Kenney marcado `estado=greybox` no manifesto; nenhum token final é cópia do Kenney.

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** Modo 9-slice da 0.20.1 pinada e API de safe-area — spike do §5 decide; fallback são bordas por componentes do `bevy_ui` **[EV]**.
- **[NV]** `bevy_feathers` não serve para HUD de jogo (síntese §7) — não adotar.
- Risco: matriz de estados explodir (45 peças × 3 tamanhos). Mitigação: gerar estados por transformação (tint/contorno) sobre 1 desenho, não redesenhar.
- Risco: foco por setas (`auto_directional_navigation` **[EV]**) errar vizinhos em grades (slots 014) — vizinhos explícitos onde a grade quebra, conforme skill `game-ui-ux`.
