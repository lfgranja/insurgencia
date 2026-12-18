# 207 — Tela-título (tela completa)

> Briefing de asset — Insurgência, 2026-12-12. Verificação web ao vivo em fontes
> primárias; **[EV]** = visto na fonte (com URL) · **[NV]** = não verificado.
> Base: síntese `docs/research/2026-12-12-assets-insurgencia.md` (§7, §7.3) +
> GDD `docs/GDD - Insurgência.md` (§12, §12.5).

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 207__tela-titulo |
| Asset (pt-BR) | Tela-título: logo, menu principal e pano de fundo do arquipélago |
| Categoria | ui |
| Onda de criação | bloco 207–218 (telas completas) |
| Prioridade | P0 |
| Depende de (IDs) | bloco 001–002 (logo/marca) · bloco 010–024 (fontes, tokens, prompts) · bloco 200–206 (componentes de UI) |
| Bloqueia (IDs) | 208 (embarque), 209 (pause), 210 (configurações) — primeira tela da pilha, define padrão de foco/rodapé |
| Impacto no jogador | identidade / legibilidade de gameplay |
| Esforço estimado | M — uma tela sóbria sobre fundo 3D/key-art existente; custo está no foco/rodapé corretos, não na arte |
| Estado no repo hoje | ausente — cliente abre direto na cena procedural (`crates/cliente/src/main.rs`: geometria procedural, HUD de texto; nenhum menu) |

## 1. Objetivo e papel no jogo

Primeira tela da pilha (síntese §7.3: "Título → Lobby (futuro) → Embarque → Partida").
O jogador lê a identidade do jogo (logo), escolhe entrar na partida, abrir
configurações ou sair. Não ensina regras: o onboarding é aprendendo fazendo
(GDD §12.5) e nenhum texto aqui pode virar tutorial — nada com mais de três
linhas nos primeiros 2 minutos de partida (GDD §12.5) e, por extensão, também
não na tela que precede a partida.

**Wireframe textual (contêineres ancorados — nunca pixel absoluto):**

```text
Raiz = contêiner tela-inteira (âncora: as 4 bordas; inset de safe-area manual —
       Bevy 0.20.1 não tem safe-area API, síntese §7)
├─ Fundo (âncora: tela inteira, atrás de tudo)
│  ├─ Key-art/cena do arquipélago ao entardecer (PNG rasterizado ou cena 3D viva)
│  └─ Véu de escurecimento inferior (gradiente) — só para garantir contraste do menu
├─ Coluna CENTRO-INFERIOR (âncora: centro horizontal × borda inferior, com respiro)
│  ├─ Logo "INSURGÊNCIA" (ImageNode; texto-imagem é exceção de logotipo)
│  ├─ Coluna de ações (Button ×4, gap por token): Jogar · Configurações · Créditos · Sair
│  └─ Linha de versão/protocolo (texto pequeno, não focável): "vX.Y · protocolo 1" [NV até bump]
├─ Contêiner RODAPÉ (âncora: borda inferior, linha horizontal centrada)
│  └─ Prompts do dispositivo ativo: confirmar / navegar / sair  (ver §4)
└─ Contêiner CANTO-SUPERIOR-DIREITO (âncora: canto, linha)
   └─ Indicador de dispositivo ativo (ícone KB/controle) — só informa; troca no 1º input
```

**Foco inicial e vizinhos.** Ao abrir, foco em **Jogar** (sempre focar algo ao
abrir uma tela — skill `game-ui-ux`). Vizinhos: ↓/Tab avança Jogar →
Configurações → Créditos → Sair; ↑ volta; wrap-around nas extremidades
(↑ em Jogar vai a Sair). ←/→ sem vizinho (coluna única). Mouse coexiste: hover
move o foco visual, clique ativa; trocar de dispositivo nunca deixa a tela sem foco.

**Prompts do dispositivo ativo (rodapé).** Uma linha só, re-renderizada quando
o dispositivo ativo muda (último input): teclado+mouse
(`[Enter] confirmar · [↑↓] navegar · [Esc] sair`), controle Xbox e PlayStation
genéricos — mapeamento de console do GDD §12.2 é **[SUPOSIÇÃO]** a validar, e é
ele que alimenta o rodapé de controle. Glifos: Kenney Input Prompts (ver §4).

**Pilha (push/pop).** Raiz da pilha: `[Título]`. Jogar → `push(Embarque-208)`
(ou `push(Carregamento-211)` se embarque for pulado em partida rápida).
Configurações → `push(Config-210)`; Créditos → `push(Créditos-213)`. Sair →
confirmação modal (§5) e só então encerra. Voltar sempre faz `pop` e devolve o
foco ao botão que abriu a tela filha.

**Estados.** *Carregando*: fundo pode ainda não ter carregado — logo e menu
aparecem sobre cor sólida (nunca tela branca). *Vazio*: não se aplica.
*Erro*: fonte/logo ausente → fallback greybox (texto "INSURGÊNCIA" em Noto Sans
400 + botões crus) sem bloquear o menu; erro nunca é tela vazia.

Se ausente hoje: o cliente cai direto na cena sem identidade nem porta de
entrada — é o estado atual; o fallback greybox é exatamente isso com menu de texto.

## 2. Direção (visual/sonora/de conteúdo)

Silhueta: arquipélago low-poly ao entardecer sobre o mar, logo como faixa
silk-screen (bloco 001–002). Paleta: mar e céu da rota-âncora do projeto com
âmbar de lamparina — instituição/comuna, nunca neon. Material: névoa leve sobre
a Ilha Central ao fundo. LOCK: logo e paleta idênticos ao bloco 002; tipografia
de título (Oswald/Anton se aprovada no bloco 010–024). EXCLUDES: magia, brilho
fantástico, bandeiras/marcas reais, texto gerado por IA no fundo, referência a
artista vivo. Tom de texto: seco e coletivo ("Jogar", "Sair"); nada de slogan eletrônico. Som: nenhum som de tela-título neste briefing (áudio é bloco
140–166); no máximo bed de menu **[NV — depende do ID de áudio correspondente]**.

## 3. Entregáveis (lista fechada)

1. `titulo-fundo-1920.png` — key-art do arquipélago (1920×1080 lógico) **ou** cena 3D viva reutilizando o ambiente; uma das duas, decisão registrada.
2. `titulo-velo-gradiente.png` — véu inferior p/ contraste (RGBA, esticável por contêiner).
3. Estados do botão de menu (×4 botões, 5 estados cada: normal, hover, foco, pressionado, desabilitado) — via tokens do bloco 200–206, sem PNG novo por estado salvo o 9-slice.
4. Linha de versão (texto vivo `Text`, nunca imagem).
5. Rodapé de prompts em 3 variantes de dispositivo: teclado+mouse, controle Xbox, controle PlayStation (glifos Kenney + tecla-em-branco p/ remapear).
6. Indicador de dispositivo ativo (ícone KB / ícone controle) — 2 arquivos.

## 4. Especificações técnicas

- Widgets headless `bevy_ui_widgets` 0.20.1: botões são *unstyled* — estilo é
  responsabilidade do jogo; estado é externo (`ValueChange`/`Activate`), padrão
  MVC documentado no crate **[EV]** https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/
- Foco visível sempre que operável por teclado (WCAG 2.4.7 AA) **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/focus-visible — indicador não é
  só cor: contorno + deslocamento/escala do token de botão.
- Foco não obscurecido: nenhum elemento (véu, toast) pode cobrir por inteiro o
  botão focado (WCAG 2.4.11 AA) **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/focus-not-obscured-minimum
- Alvos ≥44 px lógicos (WCAG 2.5.8 mínimo é 24×24 CSS px **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum; síntese §7.3
  manda usar ≥44).
- Prompts Kenney Input Prompts: CC0, 1.500 assets 64×64, glyphs Xbox/
  PlayStation/Steam Deck/Switch/teclado+mouse/touch/genéricos **[EV]**
  https://kenney.nl/assets/input-prompts . Existência do glifo
  "tecla-em-branco" no pacote baixado: **[NV]** até inventário do zip (§9).
- Referência lógica 1920×1080 com política *expand*; escala de texto até 200%
  via `RemSize` (síntese §7.3); mínimos de fonte 18 px PC **[EV via síntese §7.3]**.
- SVG só autoria; runtime = PNG rasterizado (Bevy 0.20.1 sem loader SVG,
  síntese §0.3) **[EV]**.

## 5. Caminho de produção

1. Logo e fontes vêm dos blocos 001–002 e 010–024 (não recriar aqui).
2. Fundo: key-art original (Krita) derivada do ambiente do bloco 080–095, ou cena 3D viva — decidir num spike curto de 1 dia.
3. Botões/rodapé montados sobre tokens do bloco 200–206; prompts Kenney CC0 baixados, inventariados arquivo a arquivo e recortados ao tamanho de exibição.
4. Greybox provisório = menu de texto sobre cor sólida (já é o fallback de erro); final só quando key-art + logo aprovados em escala nativa.

## 6. Licença e proveniência (ação obrigatória)

- Prompts Kenney: CC0-1.0 **[EV]** https://kenney.nl/assets/input-prompts —
  snapshot datado da página + hash no manifesto (§11 da síntese), sem crédito devido.
- Key-art/logo: obra original do projeto (cessão escrita FOSS se de terceiro).
- Campos do manifesto por arquivo (§11.1 da síntese): `id, caminho, tipo,
  estado, licenca_spdx, fonte_url, autor, data_aquisicao, sha256, bytes,
  restricoes, tecnico, verificacao`.
- Restrições: CC BY-SA/-NC/-ND fora do pacote (síntese §0.4). Pendência:
  confirmar no zip quais arquivos são "tecla-em-branco" **[NV]**.

## 7. Acessibilidade e localização

- Texto ≥4,5:1 (WCAG 1.4.3 AA, GDD §12.4); véu sob o menu existe por isso.
- Foco visível e não-obscurecido (2.4.7 / 2.4.11) **[EV]** — URLs no §4; tradução
  autorizada pt-BR da WCAG 2.2 (27/03/2025, Ceweb.br) **[EV]**
  https://www.w3.org/WAI/standards-guidelines/wcag/translations/
- Escala 200% sem perder conteúdo; alvos ≥44 px.
- pt-BR com glifos completos (auditoria do bloco de fontes); termo estrangeiro
  glossado na 1ª ocorrência no material final.
- Logo-imagem tem alternativa textual = o próprio nome da tela para leitor de tela.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Navegação só por teclado/controle da tela inteira (sem mouse), foco inicial em Jogar.
- [ ] Troca de dispositivo atualiza o rodapé em ≤1 frame lógico seguinte ao input.
- [ ] Push/pop devolve foco ao invocador (Configurações/Créditos) — testar volta.
- [ ] 1920×1080, ultrawide e janela redimensionada: nada cortado (âncoras, zero pixel absoluto).
- [ ] Escala de texto 200%: menu inteiro visível, foco não obscurecido.
- [ ] Lista de arquivos Kenney usados com hash + licença arquivada no manifesto.
- [ ] Screenshot em escala nativa revisado (silhueta do logo legível a 24 px de altura).

## 9. Riscos, alternativas e pendências [NV]

- Tecla-em-branco do Kenney pode não existir no recorte atual **[NV]** — inventário do zip decide; fallback = keycap desenhada por token (§218 trata remapeamento).
- Mapeamento de console é **[SUPOSIÇÃO]** do GDD §12.2 — rodapé de controle só vira final após teste com jogador.
- Cena 3D viva vs key-art: spike decide (custo de GPU no menu em notebooks fracos).
- API de foco direcional da Bevy 0.20.1 pinada vs docs "latest" pode divergir **[NV]** — confirmar `auto_directional_navigation` na pinada antes de fechar vizinhos.
