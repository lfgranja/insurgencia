# 014 — Slots de habilidade Q/W/E/R

> Briefing de asset (Insurgência, 2026-12-12). Base: síntese §7.3 e GDD §10/§12.2. **[EV]** com URL; **[NV]** não verificado.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 014__slots-habilidade-qwer |
| Asset (pt-BR) | Slots de habilidade Q/W/E/R (4 por função, com recarga) |
| Categoria | ui (componente HUD) |
| Onda de criação | bloco 010–024 |
| Prioridade | P0 |
| Depende de (IDs) | 010, 011, 013 (tokens), 018 (keycaps), 019 (ícones das 24), 024 (cores) |
| Bloqueia (IDs) | 207–218 (telas que embutem a fileira) |
| Impacto no jogador | legibilidade de gameplay (o que posso usar agora?) em tempo real |
| Esforço estimado | M — 1 componente × 24 conteúdos × matriz de estados; varredura cônica é o risco |
| Estado no repo hoje | ausente — habilidades são teclas soltas no código (`Q`, `B`, `C`, `P`, `G`…) sem nenhum slot visual **[EV local]** |

## 1. Objetivo e papel no jogo

Fileira de 4 slots (Q/W/E/R) da função ativa, canto inferior central-direito, mostrando ícone (019), keycap do dispositivo ativo (018), custo de Fôlego, recarga e trava por nível (desbloqueio Q nv1, W nv2, E nv3, R nv6 — GDD §10.1 **[EV local]**). O R (ultimate) é maior, com selo próprio. Passivas (Coleta Eficiente Q do Camponês, Resiliência E) não varrem. Sem este componente, o jogador não lê recarga nem falta de Fôlego — exatamente a pergunta nº 3 do GDD §12.1 ("o que falta para terminar?") sem resposta. Fallback greybox: nome da habilidade em texto sobre botão do 013.

## 2. Direção (visual/sonora/de conteúdo)

- Slot = moldura do token 013 (painel 9-slice) + ícone 019 em 1–2 cores + keycap 018 no canto inferior. Ultimate (R) ~1,35× o tamanho dos demais, com selo em cunha no canto superior (forma, não só cor).
- Recarga: véu escuro cônico + segundos em Mono (012); sem-Fôlego: dessatura do ícone + pips de Fôlego (barrinha segmentada), nunca só cinza.
- LOCKS: tamanho do slot constante entre estados (recarga não pulsa o layout); ícone nunca troca de posição; keycap reflete o dispositivo **ativo** (teclado × gamepad), nunca dois ao mesmo tempo.
- EXCLUDES: brilho/aura no slot pronto (Pilar II — nada de magia; pronto = borda acesa + keycap destacada); número de recarga dentro do ícone de 24 px; texto do nome da habilidade embutido no slot (nome vai na dica/tooltip do 013).

## 3. Entregáveis (lista fechada)

Componente (geometria e molduras, reutilizável entre funções):
1. Moldura de slot comum (Q/W/E/R) — 9-slice do 013.
2. Moldura de ultimate (R) maior + selo em cunha (2 variantes: R com e sem selo).
3. Véu de recarga cônico (máscara angular) + meio-véu linear para recargas <1 s.
4. Fileira de pips de Fôlego (segmentos 0–4) e barra fina de custo quando aplicável.
5. Keycap embutido: 3 famílias (teclado, Xbox, PlayStation genérico) × 4 teclas (Q/W/E/R + equivalentes gamepad) — arte vem do 018; aqui só o encaixe/posição.

Conteúdo (24 slots nomeados, um por habilidade do GDD §10):
6. Intelectual: Discurso Inspirador (Q), Propaganda (W), Análise Materialista (E), Plano Mestre (R).
7. Artesão: Construir Barricada (Q), Oficina de Campo (W), Armadilha Improvisada (E), Sabotagem Estrutural (R).
8. Agitador: Ato de Vandalismo (Q), Fuga pelas Sombras (W), Espalhar Rumores (E), Greve Geral (R).
9. Camponês: Coleta Eficiente (Q, passiva/ativa), Ferramentas Agrícolas (W, alterna 2 posturas), Resiliência (E, passiva), A Revolta (R).
10. Guerreiro: Ataque Forte (Q), Escudo de Milícia (W), Carga de Piquete (E), Linha de Defesa (R).
11. Aliança Mercantil: Escambo (Q), Estabelecer Rotas Comerciais (W), Monopólio Local (E), Boicote Geral (R).

Cada conteúdo = ícone 019 (256 px) + nome pt-BR (texto vivo) + custo/recarga declarados nos dados.

### Estados / foco / alvos

| Estado | Forma de leitura (nunca só cor) |
|---|---|
| Pronto | borda acesa + keycap destacada + ícone saturado |
| Em recarga | véu cônico varrendo + `Ns` em Mono 012 |
| Sem Fôlego | ícone dessaturado + pips apagados + custo riscado no tooltip |
| Silenciado (bloqueio de habilidades) | cadeado sobre o slot + texto "silenciado" no tooltip |
| Travado por nível | cadeado + número do nível de desbloqueio (`nv6`) |
| Canalizando (esta habilidade) | anel segmentado gira sincronizado ao briefing 016 |
| Passiva ativa | selo lateral "passiva", sem véu, sem keycap pulsando |

Foco: slots entram na ordem de navegação depois do mundo (mouse direto; por teclado/gamepad, foco cicla Q→W→E→R com vizinhos explícitos — grade quebrada). Alvo ≥56 lógicos (síntese §7.3) — acima do piso WCAG 2.5.8 de 24 CSS px **[EV]** — https://www.w3.org/TR/WCAG22/ .

## 4. Especificações técnicas

- Layout por contêiner ancorado (nunca posição absoluta): fileira em `Node` flexível do `bevy_ui` **[EV]** — https://docs.rs/bevy_ui/0.20.1/bevy_ui/ ; referência 1920×1080 *expand* (013 §4).
- Ícone via `ImageNode` + `texture_atlas` **[EV]** — https://docs.rs/bevy_ui/0.20.1/bevy_ui/widget/struct.ImageNode.html ; véu cônico = shader próprio ou máscara pré-renderizada por ângulo — **shader de varredura cônica [NV]** (síntese §7.3/§13.8): decidir no spike; pré-renderizar 36 passos de máscara (10° cada) é o fallback determinístico sem shader.
- Recarga/silêncio/canalização chegam por **evento** do espelho local (não polling por quadro — skill `game-ui-ux`); o componente só redesenha quando o estado muda.
- Fontes: keycap e segundos do 018/012; nome no tooltip em Noto 010.
- Botões reais são `bevy_ui_widgets::Button` (headless; `Activate`) **[EV]** — https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/ ; o antigo `Button` do `bevy_ui` está deprecated **[EV]** — https://docs.rs/bevy_ui/0.20.1/bevy_ui/widget/type.Button.html .

## 5. Caminho de produção

1. Montar a moldura sobre o token 013 com um ícone provisório (019 interino) e provar estados/foco em tela cheia.
2. Spike do véu cônico (shader × 36 máscaras) contra o pin `=0.20.1` do cliente **[EV local]** (`crates/cliente/Cargo.toml:8`).
3. Popular os 24 conteúdos a partir dos dados de habilidade (custo, recarga, canalização, passiva) — nenhum número hardcoded na arte.
4. Greybox: moldura + letra Q/W/E/R em texto (021/keycap 018 provisório) até os ícones 019 finais.
5. Validar em 1080p e em 200% de escala de texto (`RemSize` **[EV]** — https://docs.rs/bevy_text/0.20.1/bevy_text/ ).

## 6. Licença e proveniência (ação obrigatória)

- Molduras/véu: originais deste ID (Inkscape + export), cessão FOSS no manifesto.
- Ícones embutidos têm licença própria do briefing 019 — o slot **herda** a obrigação de crédito por ícone (Game-Icons.net CC BY 3.0 por ícone **[EV]** — https://game-icons.net/about.html , enquanto forem interinos).
- Keycaps: Kenney Input Prompts CC0 **[EV]** — https://kenney.nl/assets/input-prompts + https://kenney.nl/support .
- Manifesto: 1 linha por peça nova; peças herdadas referenciam o ID de origem, sem duplicar hash.

## 7. Acessibilidade e localização

- Nunca só cor (WCAG 1.4.1 **[EV]** — https://www.w3.org/TR/WCAG22/ ; XAG 103 **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-103-additional-cues ): recarga tem véu + número; sem-Fôlego tem pips + dessatura; silêncio tem cadeado.
- Texto dentro do slot (segundos, `nv6`) respeita os pisos do XAG 101 (PC 18 px / console 26 px **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-101-text-display ); a 200% os slots crescem sem cortar o ícone (XAG 101: glifos escalam junto **[EV]** — mesma URL).
- Contraste do número sobre o ícone: fundo sólido atrás do dígito (painel do 013), ≥4,5:1 (WCAG 1.4.3 **[EV]** — https://www.w3.org/TR/WCAG22/ ).
- pt-BR: nomes exatamente como no GDD §10 (lista do §3); tooltip carrega custo/recarga/alcance em frase de oportunidade (contexto selecionado) para não poluir o slot.

## 8. QA — critérios de aceitação (checáveis)

- [ ] 4 slots × 6 funções montados a partir dos dados; nenhum nome/custo divergente do GDD §10.
- [ ] Todos os 7 estados do §3 demonstrados em captura (teclado e gamepad).
- [ ] Véu cônico (ou máscaras) sem vazamento de alfa nas bordas a 56/72/112 px.
- [ ] Alvo ≥56 lógicos medido; foco visível e não obscurado (WCAG 2.4.11 **[EV]** — https://www.w3.org/TR/WCAG22/ ).
- [ ] Passivas sem véu e sem pulso; troca de postura do Camponês (W) troca o ícone no mesmo slot.

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** Shader cônico na 0.20.1 pinada (síntese §13.8) — spike decide shader × máscaras pré-renderizadas.
- **[NV]** Slugs de ícones interinos não confirmados na página do ícone (ver 019) — slot usa só ícones com página conferida ou originais.
- Risco: fileira de 4 + painel de recursos (017) + canalização (016) disputarem a base da tela a 200% — resolvido no layout-mestre do 013/024 (zonas), não encolhendo alvo abaixo de 44.
- Alternativa recusada: slot quadrado único para Q/W/E/R com letra (economia) — apaga ícone e recarga, que são a função do componente.
