# 216 — Cursor próprio do jogo (sistema de cursor) (tela completa)

> Briefing de asset — Insurgência, 2026-12-12. Verificação web ao vivo em fontes
> primárias; **[EV]** = visto na fonte (com URL) · **[NV]** = não verificado.
> Base: síntese `docs/research/2026-12-12-assets-insurgencia.md` (§7.3 "cursor
> próprio", §12.8 P2) + GDD `docs/GDD - Insurgência.md` (§12.2 mouse-direito move).

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 216__cursor-proprio |
| Asset (pt-BR) | Cursor próprio: punho/seta de lamparina por contexto (normal, pressionado, desabilitado, mover) |
| Categoria | ui |
| Onda de criação | bloco 207–218 (telas completas) |
| Prioridade | P2 |
| Depende de (IDs) | bloco 010–024 (tokens de cor/forma) · ícones §7.2 da síntese · spike de cursor da pinada (bloco 003–007) |
| Bloqueia (IDs) | nada bloqueante — é camada de apresentação sobre todas as telas/HUD de mouse |
| Impacto no jogador | legibilidade de gameplay / identidade |
| Esforço estimado | S — 4 glifos pequenos; o custo é hotspot/escala corretos em todas as densidades |
| Estado no repo hoje | ausente — cursor é o do sistema operacional em todo o cliente |

## 1. Objetivo e papel no jogo

Dar identidade material ao ponteiro quando o mouse está ativo (síntese §7.3
lista "cursor próprio" entre UI P0–P2; §12.8 o coloca no P2). O cursor **não**
substitui o foco: em telas navegáveis por teclado/controle, o indicador de foco
(WCAG 2.4.7) continua sendo a verdade — cursor e foco coexistem e nenhum dos
dois pode mentir sobre onde a ação vai acontecer.

**Wireframe textual (âncoras — cursor não é tela, mas segue a mesma regra):**
não há contêiner: o glifo é posicionado pelo ponto quente (hotspot) no canto
superior-esquerdo do desenho, nunca pixel absoluto de tela:

```text
Glifo ── hotspot (canto sup.-esq. do desenho) ── posição do ponteiro do SO/janela
├─ normal:      seta-punho apontando ao hotspot (clique = botão esquerdo)
├─ pressionado: punho fechado deslocado 1-2 px lógicos p/ baixo (feedback tátil)
├─ mover:       seta com anel de destino (botão direito = mover, GDD §12.2)
└─ desabilitado: seta + sinal de proibido (alvo não acionável sob o ponteiro)
```

**Foco inicial e vizinhos (interação com as telas).** O cursor não recebe foco
nem entra em vizinhos: ele **segue o mouse**. Ao abrir qualquer tela, o foco de
teclado nasce no controle inicial definido por ela (207–215); mover o mouse
sobre um botão **muda o foco visual para ele** (padrão das telas), e trocar para
teclado/controle devolve o foco ao último focado — nunca deixar os dois
perdidos. O glifo "pressionado" espelha o botão sob o cursor, não o focado.

**Prompts do dispositivo ativo.** Indireto: quando o mouse está ativo, os
rodapés das telas mostram prompts de mouse; o cursor "mover" (anel) só aparece
em contexto de partida/HUD, onde botão direito desloca (GDD §12.2) — em menus,
o anel some (menu não move personagem).

**Pilha (push/pop).** Transversal: o cursor por contexto é função da tela no
topo da pilha — Pause/Config (209/210) usam normal/pressionado/desabilitado;
partida usa também "mover". Trocar de tela no topo troca o conjunto, sem
empilhar cursores.

**Estados.** *Carregando*: cursor do SO (fallback). *Erro/indisponível*: se a
janela rejeitar cursor customizado **[NV API da pinada]**, cursor do sistema
permanece — nunca cursor invisível. *Vazio*: não se aplica.

## 2. Direção (visual/sonora/de conteúdo)

Seta recortada em papelão com ponta de lamparina acesa (o hotspot brilha; o
resto é silhueta escura com contorno claro): legível sobre céu claro e sombra
de ilha. LOCK: silhueta do punho, hotspot no canto do desenho, paleta dos
tokens. EXCLUDES: "mãozinha" de link de navegador copiada, seta neon, glifo que
**inverte** (não desenhar espelho por tema — o hotspot nunca muda de canto).

## 3. Entregáveis (lista fechada)

1. `cursor-normal.png` — seta, hotspot canto sup.-esq., 2 densidades (32 e 64 px de autoria; exibição por escala da janela) **[tamanhos de exibição = token; suporte exato da pinada NV]**.
2. `cursor-pressionado.png` — punho fechado (mesma silhueta/hotspot).
3. `cursor-mover.png` — seta + anel de destino.
4. `cursor-desabilitado.png` — seta + proibido (forma, não só dessaturação).
5. Fallback documentado: cursor do SO (nenhum arquivo).

## 4. Especificações técnicas

- API de cursor da Bevy 0.20.1 pinada (cursor icon por contexto/janela):
  **[NV]** até spike — não constar como fato de API neste briefing.
- Foco visível independente do cursor (WCAG 2.4.7 AA) **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/focus-visible
- Cursor não obscurece o focado (2.4.11 AA) **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/focus-not-obscured-minimum —
  glifo pequeno e hotspot preciso são o que torna isso verdade na prática.
- Kenney **não** é a fonte deste cursor (Input Prompts são prompts, não ponteiro):
  https://kenney.nl/assets/input-prompts **[EV]** lista glyphs de controle, sem
  prometer cursor de SO — por isso o desenho é original.
- SVG só autoria; runtime PNG rasterizado (síntese §0.3).

## 5. Caminho de produção

1. Spike no bloco 003–007: confirmar troca de cursor por contexto na pinada 0.20.1 no cliente minimizado.
2. Desenhar os 4 glifos como família (mesma silhueta, hotspot travado).
3. Testar sobre fundo claro/escuro e sobre botões focados (não pode cobrir o indicador).
4. Greybox = cursor do SO (já é o estado atual); final só entra se o spike aprovar.

## 6. Licença e proveniência (ação obrigatória)

- Glifos originais do projeto (cessão escrita se de terceiro) — manifesto §11 por arquivo.
- Nenhum glifo Kenney/Lucide reutilizado como cursor sem checar a licença do arquivo específico (CC0/ISC conforme o caso) e registrar.

## 7. Acessibilidade e localização

- Tamanho do cursor escala com a configuração de escala de UI (nunca miniatura ilegível a 200%).
- Estado desabilitado por forma (proibido desenhado), nunca só cinza.
- Quem navega sem mouse nunca depende do cursor (foco é a verdade, §1).

## 8. QA — critérios de aceitação (checáveis)

- [ ] Hotspot exato nos 4 glifos (clicar na ponta acerta o alvo visualizado).
- [ ] Em telas 207–215, cursor nunca cobre o indicador de foco por inteiro.
- [ ] Trocar de tela no topo da pilha troca o conjunto (mover só na partida).
- [ ] Fallback SO funciona com cursor customizado desligado/indisponível.
- [ ] Legível sobre céu, sombra e painel a 100% e 200% de escala.

## 9. Riscos, alternativas e pendências [NV]

- API de cursor por contexto na pinada **[NV]** — se não houver troca dinâmica, este briefing vira cursor único (normal) ou morre sem dano.
- Escala por densidade (HiDPI) na pinada **[NV]** até spike.
- Prioridade P2 deliberada (síntese §12.8): não roubar tempo de HUD/telas P0/P1.
