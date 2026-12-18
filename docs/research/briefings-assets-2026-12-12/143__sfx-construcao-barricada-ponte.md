# 143 — SFX de construção: barricada e ponte (canalização, corda, assentamento)

| Campo | Valor |
|---|---|
| ID / arquivo | 143__sfx-construcao-barricada-ponte |
| Asset (pt-BR) | Efeitos sonoros de construção (martelo, serra, corda, madeira, assentamento) |
| Categoria | áudio |
| Onda de criação | bloco 140 |
| Prioridade | P0 |
| Depende de (IDs) | 140, 144 (esqueleto de canalização compartilhado) |
| Bloqueia (IDs) | — |
| Impacto no jogador | legibilidade (obra em curso vs. pronta vs. destruída) / imersão material |
| Esforço estimado | M — fatiamento do martelo por evento + 2 loops curtos de trabalho |
| Estado no repo hoje | ausente — construção existe no sim; sem som nem malha final (síntese §0.2/§3.1) **[EV local]** |

## 1. Objetivo e papel no jogo

Ouvir a obra acontecer: marteladas ritmadas durante a canalização, rangido de corda tensionando, e o assentamento final seco quando a estrutura “pega”. Liga aos comandos `construir_barreira` (20 Materiais, canalização 45 ticks = 1,5 s, 200 PV, dura 360 ticks = 12 s) e `construir_ponte` (15 Materiais, canalização 45 ticks = 1,5 s, 60 PV, dura 1350 ticks = 45 s) do sim `origin/dev` **[EV]**, e ao Q do Artesão no GDD §10.3 (3×2 m, 200 PV, 12 s) **[EV]**. Sem isto, a canalização é um temporizador mudo. Fallback greybox: barra de progresso visual sem som de obra.

## 2. Direção

- **Timbre:** ferramenta real em material real — martelo sobre madeira, serra curta, corda rangendo sob tensão crescente, assentamento com baque de tábua.
- **LOCKS:** martelo é **evento fatiado** (pitch ±3% por batida, síntese §5.1), nunca loop rítmico perfeito; o assentamento final é único por estrutura.
- **EXCLUDES:** pregadora pneumática, obra de desenho animado, baque de explosão, ranger “fantasma” sem fonte visível.

## 3. Entregáveis (lista fechada)

| # | Arquivo (proposto) | Duração alvo | Tipo |
|---|---|---|---|
| 1 | `martelo_madeira_01..06.ogg` | 0,10–0,25 s cada | one-shot mono (pool de batidas) |
| 2 | `serra_curta_01..02.ogg` | 0,40–0,80 s cada | one-shot mono |
| 3 | `corda_tensionando.ogg` | 1,0–1,5 s | one-shot mono c/ fade-in (cresce na canalização) |
| 4 | `madeira_ranger_01..02.ogg` | 0,50–0,90 s cada | one-shot mono |
| 5 | `assentamento_barricada.ogg` | 0,35–0,60 s | one-shot mono (fecho) |
| 6 | `assentamento_ponte.ogg` | 0,50–0,80 s | one-shot mono (fecho + rangido final) |
| 7 | `obra_loop_trabalho.ogg` | 2,0–4,0 s | loop estéreo opcional (camada sob batidas; só se o spike de canalização pedir) |

Total: 12–13 arquivos.

## 4. Especificações técnicas

- **Formato:** OGG Vorbis; batidas/fechos mono 96–128 kbps; loop (se existir) estéreo 128–160 kbps (síntese §5). `.ogg` padrão no `AudioLoader` 0.20.1 **[EV]** https://docs.rs/bevy_audio/0.20.1/bevy_audio/struct.AudioLoader.html .
- **Loop:** só o item 7, via `PlaybackSettings::LOOP` **[EV]** https://docs.rs/bevy_audio/0.20.1/bevy_audio/ ; demais são one-shots por evento de tick/animação.
- **Duração:** canalização de 1,5 s (45 ticks) — batidas espaçadas cabem no gesto; não esticar loop p/ preencher.
- **Loudness:** pico ≤ −1 dBTP por arquivo; batidas com headroom p/ empilhamento quando vários Artesãos constroem perto (mixagem = `audio-design`).
- **Legenda:** `[martelando]`, `[corda tensionando]`, `[barricada assentada]`/`[ponte assentada]`.

## 5. Caminho de produção

1. **Foley CC0 fatiável [EV pacote]:** Kenney Impact Sounds (130 assets, tags `impact/foley`) https://kenney.nl/assets/impact-sounds — base p/ batidas/madeira; fatiar, mono, pitch ±3% na edição (não no runtime, p/ manter o derivado auditável).
2. **Gravação própria p/ corda+assentamento:** corda real tensionando e tábuas assentando — cessão FOSS no manifesto; timbre brasileiro de canteiro, sem biblioteca genérica.
3. Alternativa de pool Freesound **som a som [NV item]**: nenhum item específico foi reaberto nesta onda p/ martelo/corda — abrir a página, confirmar badge CC0/BY, só então baixar. BBC fora.
4. Greybox: batidas sintéticas em código são proibidas como “final” — silêncio até o pool passar no QA.

## 6. Licença e proveniência (ação obrigatória)

- Kenney Impact: CC0 na página reaberta **[EV]**; suporte confirma CC0 sem atribuição obrigatória https://kenney.nl/support .
- Cada batida fatiada = linha própria (140) com edição descrita (“fatiado de X, pitch −2%…”), hash do derivado.
- Gravação própria: cessão FOSS. 99Sounds/Sonniss: referência de timbre apenas; arquivos crus vedados no repo (redistribuição isolada proibida) **[EV]** — 140 §6.

## 7. Acessibilidade e localização

- Legendas pt-BR do §4 sincronizadas ao progresso da canalização; conclusão também sinalizada por mudança visual da malha (barricada/ponte pronta — síntese §3.1) **[EV]**.
- Interrupção da obra herda o estalo de 0,3 s de 144 (`[estalo — habilidade interrompida]`, síntese §5.2) — sem som de “erro musical”.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Batidas não repetem identicamente 3× seguidas (pitch/variação do pool nativamente).
- [ ] Assentamento de barricada ≠ de ponte ao ouvido (2º tem rangido final audível).
- [ ] Corda cresce em tensão percebida ao longo da canalização (sem corte abrupto).
- [ ] Mono/loop/loudness §4 conferidos; ≤ −1 dBTP; manifesto completo.
- [ ] Em obra, a legenda `[martelando]` aparece ≤0,2 s após a 1ª batida (alinhado ao feedback visual).

## 9. Riscos, alternativas e pendências [NV]

- Se o pool CC0 de martelo soar sintetizado demais, regrava-se (preferível a aceitar timbre falso) **[NV pool exato pós-download]**.
- Loop de trabalho (item 7) só entra se o spike de canalização (144) mostrar falta de camada — caso contrário, batidas discretas bastam.
