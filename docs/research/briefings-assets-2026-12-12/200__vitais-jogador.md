# 200 — Vitais do jogador (PV + Fôlego + XP)

> Briefing de asset de UI do bloco 200–206. Base: `_TEMPLATE-briefing.md`, síntese
> `docs/research/2026-12-12-assets-insurgencia.md` §7 (linhas 344–404) e GDD §12
> (linhas 900–1021). Tokens, fontes e ícones **não** são redefinidos aqui: ver
> cross-ref 010–024 (§9 deste arquivo).

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 200__vitais-jogador |
| Asset (pt-BR) | Vitais do jogador — barras de PV (pontos de vida), Fôlego e XP (experiência) do jogador local |
| Categoria | ui |
| Onda de criação | bloco 200–206 (componentes de UI restantes) |
| Prioridade | P0 |
| Depende de (IDs) | 010–024 (fontes, tokens de painel/barra, ícones de recurso/status Fôlego≠Vida) |
| Bloqueia (IDs) | 201 (mesma gramática de barra nos 5 membros), 207–218 (telas/HUD montado) |
| Impacto no jogador | legibilidade de gameplay + acessibilidade (estado corporal legível sem depender de cor) |
| Esforço estimado | M — 3 trilhas + matriz de estados; reutiliza tokens 010–024, sem raster novo além dos ícones já previstos |
| Estado no repo hoje | existe procedural parcial: HUD em texto absoluto em `crates/cliente/src/main.rs` (`DadosHud`/`coletar_dados_hud`, `TextoEstado`) — anti-exemplo a remover (síntese §7, linhas 349–351) **[EV local]** |

## 1. Objetivo e papel no jogo

Componente ancorado (canto inferior esquerdo ou inferior-central, posição final do
token 010–024) que mostra, para o **jogador local**, três magnitudes do espelho
autoritativo (`Mundo` em `crates/sim/`):

- **PV** — pontos de vida; drena com dano (ex.: gás lacrimogêneo da expulsão da
  sincronia: 8 PV/s por 3 s, §12.3 do GDD e regra do sim). PV = 0 é o estado
  terminal do personagem (regra de derrota/levantamento é do sim, **não** deste
  componente).
- **Fôlego** — recurso das habilidades Q/W/E/R (custos em §10 do GDD); regenera
  quando não usado; a regeneração é suspensa sob gás lacrimogêneo (regra do sim).
  Ícone de Fôlego (pulso) é **distinto** do de Vida (coração) — cross-ref ícones
  010–024; este briefing não redesenha nenhum dos dois.
- **XP** — experiência/progresso; nunca drena por dano, só acumula/marcos.

Perguntas que o GDD §12.1 exige que a interface responda sem explicação prévia:
“quanto resta de corpo para continuar?” e “tenho Fôlego para a próxima
habilidade?”. Se ausente, o jogador só sabe do Fôlego ao tentar Q/W/E/R e falhar
— fallback greybox atual (texto) é aceitável como placeholder, não como final.

## 2. Direção (visual/sonora/de conteúdo)

- **Forma (primário), cor (redundante):** cada trilha é uma barra horizontal
  segmentada com preenchimento decrescente da direita para a esquerda + número
  tabular (Noto Sans Mono, cross-ref 010–024) à direita. PV e Fôlego nunca
  coabitam a mesma trilha: PV = barra larga contínua com marcas de quarto (¼);
  Fôlego = barra mais curta com **pips** (segmentos discretos, 1 pip = passo de
  custo mínimo) — silhuetas diferentes impedem confusão PV×Fôlego sem ler o rótulo.
- **Paleta:** herdada dos tokens 010–024 (não redefinir aqui). Referência de rota
  só se aplica a variantes Comuna/Corporação de painel, também de 010–024.
- **LOCKS:** ordem fixa PV→Fôlego→XP; rótulos pt-BR permanentes (“PV”, “Fôlego”,
  “XP”) glossados na 1ª ocorrência em material de onboarding; números sempre
  visíveis (nunca só barra); sem animação de “brilho” contínua em estado normal.
- **EXCLUDES:** coração ≠ pulso de Fôlego trocados; magia/efeito fantástico;
  texto embutido em imagem; marca real; referência a artista vivo; ícone de
  escudo sobre PV (escudo tem slot próprio em 010–024, não neste componente).

### Matriz estado × forma (nunca só cor)

| Estado | PV (forma) | Fôlego (forma) | XP (forma) | Cor (redundante) |
|---|---|---|---|---|
| Cheio | trilha inteira preenchida + marcas ¼ visíveis | todos os pips preenchidos | trilha contínua no nível atual | paleta do token |
| Parcial (50–99%) | preenchimento recua; marca ¼ rompida visível | pips acendem por passo de custo | idem PV | idem |
| Baixo (PV <25% / Fôlego < custo mínimo) | preenchimento <¼ **+ contorno tracejado espesso** + número sublinhado | pips restantes <1 custo: moldura tracejada | n/a (XP não tem “baixo”) | âmbar/vermelho do token |
| Zerado | trilha **vazia com X diagonal** dentro + número “0” | moldura vazia com cadeado de custo (custo > Fôlego) | barra de nível vazia só em virada de nível | cinza token |
| Em regeneração (Fôlego) | n/a | último pip **meio-preenchido** (hachura diagonal) até completar | n/a | neutro |
| Sob gás (efeito do sim) | ícone de estado (máscara industrial, de 010–024) **antes** do número + PV com hachura | pips com hachura (regeneração suspensa visível) | inalterado | paleta de alerta do token |

Regra WCAG aplicada: “Color is not used as the only visual means of conveying
information” **[EV]** https://www.w3.org/WAI/WCAG22/Understanding/use-of-color.html
— daí forma (tracejado/X/hachura/pip) carregar o significado, a cor só reforça.

## 3. Entregáveis (lista fechada)

Um por linha; raster só dos ícones de estado enumerados (demais ícones = 010–024):

1. `vitais-painel` — contêiner ancorado PV+Fôlego+XP (9-slice de 010–024), sem raster próprio exceto o painel.
2. `vitais-pv` — trilha ¼ segmentada (código; preenchimento por largura) + número tabular.
3. `vitais-pv-baixo` — variante forma: contorno tracejado espesso + sublinhado numérico (código/CSS de token, sem PNG novo).
4. `vitais-pv-zero` — variante forma: X diagonal sobre trilha vazia (SVG autoria → PNG 128 px, ver §4).
5. `vitais-folego` — trilha em pips discretos (código; N pips = parâmetro do token).
6. `vitais-folego-regenerando` — pip meio-preenchido hachurado (código).
7. `vitais-folego-sem-custo` — moldura tracejada + cadeado de custo (ícone cadeado de 010–024; aqui só a composição).
8. `vitais-xp` — trilha contínua de nível + número; marco de nível = tick vertical no fim.
9. `vitais-estado-gas` — slot de ícone de estado à esquerda do PV (ícone de 010–024; este briefing só reserva o slot e a hachura).
10. `vitais-contact-sheet` — folha de contato (estados × 100%/200% de escala) p/ QA §8.

Sem item vago: nenhum outro raster; barras são retângulos de token, não imagens.

## 4. Especificações técnicas

- **Engine Bevy 0.20.1:** widgets headless sem estilo próprio — “no inherent
  styling” e estado externo do aplicativo via evento `ValueChange`
  **[EV]** https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/
  Este componente é **somente-leitura** (display): não usa `Slider`
  (interativo) para PV/Fôlego/XP; usa `Node`+`Text` com largura em `Percent`
  via `Val::Px/Percent/Em/Rem`
  **[EV]** https://docs.rs/bevy_ui/0.20.1/bevy_ui/enum.Val.html
  e escala global `UiScale`
  **[EV]** https://docs.rs/bevy_ui/0.20.1/bevy_ui/
- **Formato:** SVG só autoria; runtime = PNG RGBA rasterizado offline (síntese
  §0.3: sem loader SVG na 0.20.1 pinada) **[EV local]** síntese linhas 47–48.
  Ícone `vitais-pv-zero` (X) e hachuras gerados como PNG 128 px (síntese §7.2:
  recurso/estado = 128 px) **[EV local]** síntese linha 383.
- **Alvos/escala:** componente **não interagível** (sem alvo de ponteiro);
  números ≥18 px lógicos @1080p PC e ≥26 px @1080p console/TV **[EV]**
  https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/101
  (mínimos XAG 101; versão docs.xbox.com:
  https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-101-text-display ).
  Escala de texto até 200% sem perda de conteúdo **[EV]** mesma URL XAG 101.
  Contraste de texto ≥4.5:1 (grande escala ≥3:1) **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html ;
  contraste não-textual (bordas das trilhas) ≥3:1 **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html
- **Foco gamepad:** nenhum (não focável); não entra na ordem de foco. Se um dia
  for focável p/ leitura por leitor de tela, herda o anel de foco de 010–024 com
  contraste ≥3:1 **[EV]** 1.4.11 acima.
- **Eventos que dirigem (sem polling):** sistemas com filtro `Changed<T>` sobre
  componentes-espelho locais (`PvAtual`, `FolegoAtual`, `XpAtual`) atualizados
  pela ponte sim→UI **só quando o valor muda**; renderização por `observe`
  (observer de inserção/substituição do componente) — padrão “widget detecta
  quando o componente é inserido ou substituído” **[EV]**
  https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/
  Correção local ↔ servidor (tolerância 0,2 s do GDD §12.3) não muda a forma.
- **Exceções contínuas justificadas:** (a) **regeneração de Fôlego** — o pip
  meio-preenchido avança continuamente; justificativa: é grandeza temporal, não
  estado discreto; mesmo assim o redesenho só ocorre em `Changed<FolegoAtual>`
  por passo de pip (quantizado), nunca por frame. (b) **dano contínuo de gás**
  (8 PV/s × 3 s, GDD §12.3/sim): o número pisca por tick de dano via `Changed`,
  sem animação livre decorrida.

## 5. Caminho de produção

1. Greybox procedural em código (retângulos + `Text`) sobre tokens 010–024 —
   provisório, **sem binário** versionado como “final”.
2. Ícones de estado originais (Inkscape, mestre SVG 512² conforme síntese §7.2)
   → rasterizar PNG 128 px offline → importar como `ImageNode`.
3. Barras/hachuras/tracejados em código (9-slice e bordas de 010–024), nunca em PNG.
4. Nada de geração de imagem com texto embutido; texto é `Text` nativo (XAG 102:
   imagens não devem conter texto, exceto logotipos) **[EV]**
   https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/102
5. Revisão em engine minimizado (`--minimizado`, regra do repo) a 100% e 200%.

## 6. Licença e proveniência (ação obrigatória)

- Produção original do projeto (código + SVG autoria próprios): sem cessão de
  terceiros; registrar no manifesto (§11 da síntese, linhas 531–534) com
  `id, caminho, tipo, estado, licenca_spdx, fonte_url, autor, data_aquisicao,
  sha256, bytes, restricoes, tecnico, verificacao` **[EV local]**.
- Ícones reaproveitados de 010–024 seguem a licença **daquele** briefing
  (interino Game-Icons.net CC BY 3.0 com crédito por ícone / destino final
  original — síntese §7.2, linhas 379–384) **[EV local]**; snapshot datado da
  licença em `LICENSES/` antes de qualquer cópia p/ `assets/` (síntese §11.2)
  **[EV local]**. Pendência: hashes finais só após rasterização — **[NV]** até lá.
- Restrições: CC BY-SA/NC/ND fora do pacote (síntese §0.4) **[EV local]**.

## 7. Acessibilidade e localização

- **Forma+número, nunca só cor:** matriz §2 (WCAG 1.4.1 **[EV]** URL em §2;
  XAG 103: “Color alone should never be used”, canais múltiplos **[EV]**
  https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/103 ).
- **Contraste:** texto ≥4.5:1 / grande ≥3:1 **[EV]** 1.4.3 (URL §4);
  não-texto ≥3:1 **[EV]** 1.4.11 (URL §4); modo alto contraste ≥7:1 quando
  ligado **[EV]** https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/102
  (XAG 102). Daltonismo só troca a paleta (010–024); formas intactas (síntese
  linha 402) **[EV local]**.
- **Escala 200%:** via `Rem`/`UiScale` (síntese linha 401) **[EV local]**;
  XAG 101 exige leitura até 200% sem rolagem nos dois eixos **[EV]**
  https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/101
- **Foco não obscurecido:** vitais nunca cobrem o contador de sincronia central
  (síntese linha 392; WCAG 2.4.11: componente focado não pode ficar totalmente
  oculto **[EV]** https://www.w3.org/WAI/WCAG22/Understanding/focus-not-obscured-minimum.html ).
- **Localização:** pt-BR com glifos completos (Noto Sans c/ 600/700/800,
  cross-ref 010–024; auditoria Á…Ç…ªº ß… pendente **[NV]** síntese linhas
  363–366). Termos “PV”, “XP” glossados na 1ª ocorrência no material final.
  Referência DE: WCAG em alemão é tradução **não oficial** da 2.1 (15/06/2022),
  sem edição autorizada 2.2 localizada **[EV]** (índice W3C consultado —
  https://www.w3.org/WAI/standards-guidelines/wcag/translations/ ); texto DE de
  “Fôlego”/glossário = **[NV]** até fonte primária DE 2.2. PT-BR tem tradução
  autorizada da WCAG 2.2 (27/03/2025) **[EV]** mesma URL W3C acima.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Matriz §2 legível em captura/contato a 1080p e 200% (screenshot de referência arquivada).
- [ ] PV zerado mostra X+“0”; Fôlego < custo mínimo mostra moldura tracejada (teste visual com valores forçados no espelho).
- [ ] Nenhum redesenho sem `Changed<*Atual>` (contagem de trocas de componente em log de teste = nº de mudanças do sim).
- [ ] Contraste medido: texto ≥4.5:1, bordas ≥3:1 (ferramenta de contraste; XAG 102 lista CCA/Accessibility Insights) **[EV]** URL XAG 102 §7.
- [ ] Manifesto §11 preenchido + `LICENSES/` com snapshot (síntese §11.2) **[EV local]**.
- [ ] Cliente roda minimizado sem erro; barras não cobrem o centro (sincronia).

## 9. Riscos, alternativas e pendências [NV]

- **Cross-ref 010–024 (não duplicar):** fontes (Noto Sans 600/700/800), tokens
  de painel/barra/botão, ícones de recurso (Vida/Fôlego/XP) e de estado (gás)
  são definidos nos briefings 010–024. No disco: 010–018 já existem no disco em 12/12/2026 (fontes/tokens/slots/sincronia/canalização/recursos/prompts); 019–024 (ícones) pendentes no inventário final **[EV local]** — qualquer divergência de token ali descoberta volta p/ cá.
- **[NV]** Passo exato (quantos pips = custo mínimo) depende da tabela de custos
  final §10 do GDD/sim; se o custo mínimo mudar, só o parâmetro muda.
- **[NV]** Variante “escudo ativo sobre PV” (redução de 15% no gás, regra do
  sim) — slot existe em 010–024; forma final (anel vs. moldura) decide-se lá.
- Alternativa rejeitada: `Slider` interativo p/ exibir PV — arrastável por
  engano e viola somente-leitura; slider fica p/ telas de ajuste (205/207+).
