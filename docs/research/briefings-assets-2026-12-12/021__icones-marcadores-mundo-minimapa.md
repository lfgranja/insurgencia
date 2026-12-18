# 021 — Marcadores de mundo e minimapa

> Briefing de asset (Insurgência, 2026-12-12). Base: síntese §7.2/§7.3 e GDD §12.3 (mapa de rotas). **[EV]** com URL; **[NV]** não verificado.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 021__icones-marcadores-mundo-minimapa |
| Asset (pt-BR) | Marcadores (quadrantes, nós, equipe/inimigo, seta do jogador) e glifos do minimapa/mapa de rotas |
| Categoria | ui (ícones/marcadores) |
| Onda de criação | bloco 010–024 |
| Prioridade | P0 |
| Depende de (IDs) | 019 (traço), 020 (estados de ilha), 024 (cores/temas) |
| Bloqueia (IDs) | 023 (atlas — marcadores 64 px entram nele) |
| Impacto no jogador | legibilidade de gameplay (onde estou, quem é aliado, o que falta capturar) |
| Esforço estimado | M — sistema de 4 famílias de marcadores + legenda; o mapa esquemático é desenho, não captura |
| Estado no repo hoje | ausente — sem minimapa nem marcadores no cliente **[EV local]** |

## 1. Objetivo e papel no jogo

Marcadores que vivem em dois lugares: **no mundo** (sinais flutuantes sobre objetivos: alavanca, placa de sincronia, ponto de coleta, máquina marcada pela Análise Materialista) e **no minimapa/mapa de rotas** (esquemático por nós — nunca *screenshot* do 3D, síntese §7.3): ilhas como nós ligados pelas rotas, Delta como malha ≥5 nós **[HIPÓTESE]** do GDD §12.3, Ilha Central com destaque duplo, rotas temporárias (Ponte Provisória, Rotas Comerciais) como **linha pontilhada** que some ao fim. Cada marcador responde "é meu, é do time, é problema?" sem depender de cor. Sem eles, o jogador não distingue aliado de Súdito nem nó capturado de latente. Fallback greybox: triângulo colorido do 013 com letra da equipe em texto.

## 2. Direção (visual/sonora/de conteúdo)

- **Forma-base por tipo de entidade no mundo**: losango = objetivo interagível (alavanca/placa/máquina), círculo = ponto de recurso, chevron duplo = entrada de sincronia/saída de ilha. No minimapa, a mesma forma em miniatura sobre o nó da ilha.
- **Afiliação por borda, nunca só cor**: aliado = borda cheia, equipe local destacada com cor do tema (024); inimigo = borda tracejada + corte; neutro = borda pontilhada fina. Cor redundante, forma primária (XAG 103).
- Contorno de ilha: **tracejado = não capturada, preenchido = capturada, duplo = Ilha Central** (GDD §12.3).
- LOCKS: seta do jogador apontando para a frente do avatar (nunca "para cima" fixa no mapa rotativo futuro — o mapa esquemático é orientado ao norte até decisão contrária); marcador nunca cobre o avatar; pulso só por escala (forma+escala, síntese §9 motion), sem piscar agressivo (WCAG 2.3.1 **[EV]** — https://www.w3.org/TR/WCAG22/ ).
- EXCLUDES: marcador em forma de arma/caveira para inimigo (estereótipo de violência vazia; inimigo = forma de afiliação, não de ameaça); foto/miniatura do mundo 3D no minimapa; seta de fluxo como glifo de fonte (é forma desenhada).

## 3. Entregáveis (lista fechada)

Mundo (4 famílias × 3 afiliações = 12 peças + base):
1. Losango de objetivo (alavanca, placa, máquina, ponto de coleta marcado) — aliado/time/neutro-inimigo por borda.
2. Círculo de recurso (ponto de coleta; variante por ícone de recurso do 020 dentro do círculo).
3. Chevron duplo de entrada (sincronia/ponte) — 3 afiliações.
4. Marcador de estrutura marcada (Análise Materialista: losango com ponto central, visível através do terreno por 10 s — GDD §10.2).

Minimapa / mapa de rotas (8 conjuntos):
5. Nó de ilha nos 8 estados do 020 (miniatura 16–24 px) + anel de destaque duplo da Ilha Central.
6. Ligações de rota (linha cheia = permanente; **pontilhada = temporária** com 2 larguras).
7. Seta do jogador (1) + setas de equipe (5 membros, com anel de ult por preenchimento herdado do sistema de equipe da síntese §7.3 — geometria do anel definida aqui: arco externo 0–100%).
8. Marcador de objetivo do time (`defesas enfraquecidas`/ilha preparada: borda tracejada→preenchida, GDD §12.3) + contador de presença (`2 ⚠ ×2` como texto vivo com glifo de alerta do 020 — o ⚠ é imagem, nunca emoji de fonte).
9. Legenda do minimapa: 8 estados de ilha + 3 afiliações + rota temporária (grade com nome em texto, Noto 010).
10. Moldura do minimapa circular (anel do 013, canto do mapa) + variante em tela cheia do mapa (M) com a mesma legenda.

Total nominal: 12 + 4 + 8 conjuntos (contagem por conjunto no ledger; divergência = item faltante).

### Estados / foco / alvos

- Estados do marcador: normal, em objetivo (pulso por escala ≤300 ms **[EV síntese §9]**), expirando (rota temporária desaparece, não pisca), destacado por evento (curto, ≥ sobrescrita de contraste).
- Foco: marcadores **não focáveis** e não clicáveis (o mapa em tela cheia pode ter foco de ilha para leitura — foco é do painel 207+, este ID entrega a forma focada: anel duplo).
- Alvos: nenhum — marcadores são leitura, nunca alvo de clique em partida (evita misclick em combate).

## 4. Especificações técnicas

- Mestres SVG 512² (mesma folha 019/020); export PNG 64² (mundo) e 32²/24²/16² (minimapa) com alfa real (síntese §7.2: marcador 64 px) via `ImageNode` **[EV]** — https://docs.rs/bevy_ui/0.20.1/bevy_ui/widget/struct.ImageNode.html .
- No mundo 3D, marcadores são *sprites* de HUD ancorados por projeção (código do cliente) ou painéis `ImageNode` — a API exata de ancoragem em mundo na 0.20.1 pinada: **[NV]** (spike com o 022/023); o que está especificado é a **arte** e seus tamanhos.
- Rotas temporárias pontilhadas: padrão de traço repetível (tile de 24 px) ou linha procedural — entregar o tile, a fiação é do mapa (207+).
- Contraste do marcador sobre o mundo mais claro ≥3:1 (WCAG 1.4.11 **[EV]** — https://www.w3.org/TR/WCAG22/ ) com halo sólido atrás quando necessário (013).

## 5. Caminho de produção

1. Desenhar as 4 famílias de mundo a partir da folha 019 com teste de leitura sobre fundos 3D reais (capturas do cliente minimizado).
2. Derivar o sistema de minimapa da forma-base de ilha do 020 (8 estados) + anel da Ilha Central.
3. Interinos: **nenhum** game-icons neste ID (marcadores são sistema próprio; slug de marcador genérico seria **[NV]** e destoaria) — chrome pontual (seta, alerta) pode vir do Lucide ISC nomeado **[EV]** — https://raw.githubusercontent.com/lucide-icons/lucide/main/LICENSE .
4. Tile pontilhado + molduras; grade de contato 16/24/64 px sobre fundo de jogo e sobre o esquema do mapa.

## 6. Licença e proveniência (ação obrigatória)

- Originais deste ID (cessão FOSS); eventual chrome Lucide ISC registrado por nome de ícone **[EV]** — URL acima.
- Manifesto por peça (mundo 64², minimapa derivados contam como exports do mesmo mestre: 1 linha por mestre + hashes por export).

## 7. Acessibilidade e localização

- Afiliação por borda/forma + cor (nunca só cor): aliado/inimigo/neutro distinguíveis em escala de cinza — teste de QA obrigatório (XAG 103 **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-103-additional-cues ).
- Legenda sempre presente no mapa (M) e acessível no minimapa: os 8 estados nomeados em texto (GDD §12.3 + síntese §7.3) — WCAG 1.1.1 **[EV]** — https://www.w3.org/TR/WCAG22/ .
- Sem piscar rápido: transições ≤300 ms e pulso por escala respeitando reduzir-movimento (WCAG 2.3 **[EV]** — mesma URL).
- Nomes de ilha/rota em texto vivo (Noto 010) sobre o esquema, nunca desenhados na imagem; em DE a legenda dimensiona ao texto (013).

## 8. QA — critérios de aceitação (checáveis)

- [ ] 12 marcadores de mundo legíveis a 24 px sobre os fundos mais claros do cliente (capturas anexadas).
- [ ] Estados de ilha a 16 px distinguíveis em escala de cinza (teste cego com a legenda ao lado).
- [ ] Rota temporária pontilhada vs. permanente distinguível sem cor; desaparecimento ao expirar sem flash.
- [ ] Ilha Central com destaque duplo inconfundível com Convertido (par documentado).
- [ ] Nenhum marcador cobre o avatar em nenhuma distância de câmera testada.

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** API de ancoragem de sprite-de-mundo na 0.20.1 pinada e mapa orientado ao norte × ao avatar — spikes do cliente; a arte não depende da resposta (tamanhos cobrem os dois).
- **[HIPÓTESE]** malha do Delta ≥5 nós e minimapa "esquemático por nós" — a forma dos nós é parametrizável; fixar contagem de ilhas é decisão do GDD §8/módulo, não deste artefato.
- Risco: 3 afiliações × 4 famílias explodir em leitura — mitigação: borda como única variável (12 peças derivadas de 4 desenhos).
- Alternativa recusada: minimapa como captura/screenshot do 3D (ilegível, síntese §7.3 manda esquemático) ou seta de objetivo única para tudo (apaga afiliação).
