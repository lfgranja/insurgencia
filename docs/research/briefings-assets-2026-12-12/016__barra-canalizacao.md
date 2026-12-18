# 016 — Barra de canalização

> Briefing de asset (Insurgência, 2026-12-12). Base: síntese §7.3/§4 e GDD §10/§12.3. **[EV]** com URL; **[NV]** não verificado.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 016__barra-canalizacao |
| Asset (pt-BR) | Barra de canalização (HUD inferior-central + retorno de interrupção) |
| Categoria | ui (componente HUD) |
| Onda de criação | bloco 010–024 |
| Prioridade | P0 |
| Depende de (IDs) | 010 (Noto), 013 (tokens), 024 (cores) |
| Bloqueia (IDs) | — (componente terminal) |
| Impacto no jogador | legibilidade de gameplay (ação material vulnerável sendo lida em tempo real) |
| Esforço estimado | S — barra segmentada + 3 estados; sem arte nova além da moldura do 013 |
| Estado no repo hoje | ausente — progresso de coleta/construção existe só como texto `X/Y` na HUD atual **[EV local]** |

## 1. Objetivo e papel no jogo

Barra inferior-central (nome da ação, %, segmentos) durante toda canalização — coleta (180 ticks no sim), construção, Plano Mestre (3 s), Sabotagem Estrutural (4 s), Organizar Célula (6 s), Rotas Comerciais (2 s) — mais o **retorno de interrupção**: soltar o controle, sofrer dano ou sair do raio de 2 m quebra a barra em vermelho, some em 0,8 s e deixa "Canalização interrompida" por 1,5 s com estalo mecânico (GDD §12.3 **[EV local]**). Responde à pergunta nº 3 do GDD §12.1. O anel diegético no mundo (giz Ø1,6 m da síntese §4) é VFX de outro ID; aqui é só a barra de HUD, última camada de leitura. Sem ela, interromper é indistinguível de "não aconteceu nada".

## 2. Direção (visual/sonora/de conteúdo)

- Barra segmentada (10 segmentos) em moldura do 013, nome da ação em Noto 600 à esquerda, `%` em Mono (012) à direita. Segmento aceso = tempo decorrido; o último segmento pisca **uma vez** por segundo (ritmo, não fulgor).
- Interrompida: barra trincada (desenho de rachadura, forma) + texto, nunca só vermelha.
- LOCKS: largura fixa (não cresce com o %); progresso perdido **não** é reembolsado — visualmente volta a 0; a barra some em 0,8 s após interrupção (não segura a tela).
- EXCLUDES: barra sobre a cabeça do personagem como única leitura (GDD menciona; aqui a forma canônica é a HUD inferior-central da síntese §7.3 — a versão sobre a cabeça, se entrar, é o anel diegético do VFX, não este componente); cor de "magia" (azul/roxo de conjuração) — paleta é material (024).

## 3. Entregáveis (lista fechada)

1. Moldura da barra (trilho + 10 segmentos) em SVG mestre + PNG 128 px de altura.
2. Segmento aceso / apagado / último-segmento (3 variantes de tint sobre a mesma forma).
3. Rachadura de interrupção (sobreposição em 2 ângulos) + estado "quebrada".
4. Textos vivos: nome da ação (Noto 600), `%` (Mono), mensagem "Canalização interrompida" (Noto 700, 1,5 s).
5. Chip de causa da interrupção (ícone 020: dano / soltura / distância) — 3 glifos pequenos que acompanham a rachadura.

### Estados / foco / alvos

| Estado | Leitura |
|---|---|
| Canalizando | segmentos enchendo + nome + `%` |
| Quase completa (≥90 %) | último segmento destacado por forma (borda dupla) |
| Interrompida | rachadura + chip de causa + mensagem 1,5 s; some em 0,8 s |
| Completa | flash único de borda (≤300 ms) e some — nunca fica acesa |

Foco: não focável. Alvo: não interativo; a zona inferior-central (abaixo dos slots 014, acima das legendas 022) é reservada no layout-mestre. Contraste: texto sobre painel do 013.

## 4. Especificações técnicas

- `bevy_ui` 0.20.1: contêiner ancorado inferior-central, `Display::Flex`, segmentos como filhos com `BackgroundColor` trocado por evento **[EV]** — https://docs.rs/bevy_ui/0.20.1/bevy_ui/ . Sem shader necessário: 10 segmentos discretos bastam (a síntese pede "segmentos").
- Texto via `bevy_text` (Noto 010 nome; Mono 012 `%`) **[EV]** — https://docs.rs/bevy_text/0.20.1/bevy_text/ .
- Atualização por **evento** do espelho local a cada mudança de segmento (não polling por quadro); a interpolação entre segmentos é proibida (segmento discreto é a especificação).
- Resolução de exibição: barra ≥320 lógicos de largura a 100%; a 200% cresce sem empurrar os slots (zona própria).
- O estalo sonoro pareado (0,3 s) é do bloco de áudio (140+); aqui se entrega só a legenda/texto equivalente e o gatilho visual.

## 5. Caminho de produção

1. Desenhar trilho/segmentos/rachadura no vetor sobre a grade do 013; aprovar em escala nativa sobre fundo 3D claro.
2. Montar com segmentos por `BackgroundColor` + `ImageNode` da rachadura **[EV]** — https://docs.rs/bevy_ui/0.20.1/bevy_ui/widget/struct.ImageNode.html .
3. Ligar aos eventos do espelho (início/progresso/interrupção-causa/conclusão) — canalizações existentes no sim: coleta, construção, plano mestre, sabotagem, organizar célula, rotas.
4. Greybox: barra única 013 com `%` em texto até segmentos/rachadura entrarem.

## 6. Licença e proveniência (ação obrigatória)

- Tudo original deste ID sobre os tokens do 013; chips de causa herdam a licença dos glifos do 020.
- Manifesto: 5 linhas (moldura, segmentos, rachadura ×2, chip ×3 contam como peças do 020 referenciadas).

## 7. Acessibilidade e localização

- Interrupção legível sem áudio (GDD §12.4: desligar o áudio não remove informação **[EV local]**): rachadura + mensagem + chip de causa são os três canais (XAG 103 **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-103-additional-cues ).
- Nunca só cor: progresso tem segmentos + `%`; interrupção tem rachadura + texto (WCAG 1.4.1 **[EV]** — https://www.w3.org/TR/WCAG22/ ).
- Pisos de texto do XAG 101 (18/26 px, 200% **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-101-text-display ); nome da ação em caixa de frase, não caixa-alta (rótulos de 1–2 palavras isentos).
- Nomes de ação pt-BR do GDD §10 (ex.: "Plano Mestre", "Sabotagem Estrutural", "Organizar Célula"); o slot do nome dimensiona ao texto (DE é mais longo que pt-BR, que é mais longo que EN).

## 8. QA — critérios de aceitação (checáveis)

- [ ] Canalização completa, interrompida por dano, por soltura e por distância — 4 sequências capturadas, causa legível nas 3 interrupções.
- [ ] Barra some em 0,8 s (±0,1) após interrupção; mensagem dura 1,5 s (±0,2).
- [ ] Com filtro de daltonismo, progresso e interrupção distinguíveis por segmento/rachadura.
- [ ] A 200% de escala, a barra não cobre slots (014) nem legendas (022).
- [ ] Nenhum redesenho por quadro quando o segmento não muda (evento, não polling — inspeção do sistema).

## 9. Riscos, alternativas e pendências [NV]

- Risco: duas canalizações sobrepostas (local + observada de aliado) — especificação: barra própria sempre presente; canalização alheira visível só via anel diegético do mundo (VFX), não nesta HUD.
- **[NV]** Nomes finais das ações de coleta/construção no texto da barra seguem o GDD §10/§11, não os verbos internos do sim (`coletar_materiais` etc. são internos — nunca exibir o nome interno ao jogador).
- Alternativa recusada: barra circular sobre o personagem como forma principal — some no meio da ação e conflita com o anel de sincronia (015).
