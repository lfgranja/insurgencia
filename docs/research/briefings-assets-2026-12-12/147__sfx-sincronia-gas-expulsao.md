# 147 — SFX de sincronia, gás lacrimogêneo e expulsão (entrada escalonada)

| Campo | Valor |
|---|---|
| ID / arquivo | 147__sfx-sincronia-gas-expulsao |
| Asset (pt-BR) | Efeitos sonoros de sincronia (1/2/3), gás lacrimogêneo, tosse e baque de expulsão |
| Categoria | áudio |
| Onda de criação | bloco 140 |
| Prioridade | P0 |
| Depende de (IDs) | 140, 144 (estalo de interrupção não se aplica aqui) |
| Bloqueia (IDs) | — |
| Impacto no jogador | legibilidade crítica (janela de 5 s e punição escalonada ouvidas) / acessibilidade |
| Esforço estimado | M — cliques simples + gravação própria obrigatória de gás/tosse/baque |
| Estado no repo hoje | ausente — sincronia/gás existem no sim; sem som (síntese §0.2/§3.4) **[EV local]** |

## 1. Objetivo e papel no jogo

Na Rota Central, três sinais dentro de 5 s abrem o desafio; fora disso, o próximo sinalizador é punido. Sons: clique de placa por participante (1/2/3, síntese §5.1), confirmação ao fechar 3/3, e — na falha/entrada escalonada — hiss de gás + tosse + baque de expulsão. Liga ao comando `sinalizar_sincronia` do sim `origin/dev` **[EV]**: janela 150 ticks (5 s × 30 Hz), memória escalonada 150 ticks, gás 90 ticks (3 s) a 8 HP/s com escudo −15% contínuo, expulsão p/ `POSICAO_EXPULSAO_SINCRONIA` (0, −6) **[EV sim]**; GDD §12.3 confirma 5,0 s, barra vermelha e expulsão após 3 s de exposição **[EV]**. Sem isto, a punição escalonada é invisível p/ quem não está olhando o contador. Fallback greybox: barra circular N/3 + segmentos (síntese §7.3), som mudo.

## 2. Direção

- **Timbre:** placa metálica pisada/clique de estágio; gás = válvula sibilante real (hiss pressurizado), tosse seca de esforço, baque surdo de corpo caindo/tapeando no chão — sem efeito “verde ácido” de desenho.
- **LOCKS:** gás/tosse/baque são **gravação própria** (síntese §5.1: “gravar”) — voz de terceiros sem cessão é proibida; sincronia 1/2/3 usa a mesma fonte em pitch crescente (como 146).
- **EXCLUDES:** sirene de alarme contínuo, choro/grito de dor, tosse cômica, hiss de cobra, explosão.

## 3. Entregáveis (lista fechada)

| # | Arquivo (proposto) | Duração alvo | Tipo |
|---|---|---|---|
| 1 | `sincronia_clique_1.ogg` | 0,08–0,15 s | one-shot mono |
| 2 | `sincronia_clique_2.ogg` | 0,08–0,15 s | one-shot mono |
| 3 | `sincronia_clique_3.ogg` | 0,08–0,15 s | one-shot mono |
| 4 | `sincronia_confirmacao.ogg` | 0,30–0,50 s | one-shot mono (trava 3/3) |
| 5 | `gas_hiss_loop.ogg` | 2,0–3,0 s | loop mono (fecha nos 3 s de exposição) |
| 6 | `gas_tosse_01..02.ogg` | 0,40–0,70 s cada | one-shot mono (gravação própria) |
| 7 | `gas_baque_expulsao.ogg` | 0,30–0,50 s | one-shot mono (baque surdo) |

Total: 8 arquivos. Hiss é loop com corte no tick da expulsão (fade de mixagem = `audio-design`).

## 4. Especificações técnicas

- **Formato:** OGG Vorbis; cliques/tosse/baque mono 96–128 kbps; hiss loop mono (fonte única, sem ambiente estéreo) 96–128 kbps (síntese §5). `.ogg` padrão do `AudioLoader` 0.20.1 **[EV]** https://docs.rs/bevy_audio/0.20.1/bevy_audio/struct.AudioLoader.html .
- **Loop:** só o hiss, via `PlaybackSettings::LOOP` **[EV]** https://docs.rs/bevy_audio/0.20.1/bevy_audio/ , parado no tick 90 da exposição.
- **Duração:** janela de sincronia total de 5 s — cliques não podem sangrar um no outro se três sinais chegarem em 0,3 s.
- **Loudness:** pico ≤ −1 dBTP; hiss propositalmente presente mas sem mascarar a tosse; baque sem pico de subwoofer agressivo.
- **Legenda:** `[sincronia — 1 participante]`, `[sincronia — 2 participantes]`, `[sincronia pronta — desafio iniciado]`, `[gás lacrimogêneo — tossindo]`, `[expulso da ilha]` (modelo síntese §5.2) **[EV]**.

## 5. Caminho de produção

1. Cliques 1–3: mesma estratégia de 146 (fonte metálica CC0/gravação própria, pitch declarado) **[NV item Freesound]**.
2. Gás/tosse/baque: **gravar** — válvula/spray em ambiente controlado (som de hiss, sem produto real), tosse de voluntário com cessão FOSS escrita, baque em colchão/piso com corpo. Nunca biblioteca de tosse alheia sem ficha.
3. Entrada escalonada (memória 150 ticks): o hiss dispara também no sinalizador tardio — comportamento do sim, não arquivo novo.
4. Greybox: contador visual N/3 + barra 5 s sem camada sonora. BBC **expressamente fora** (sua biblioteca é a tentação proibida aqui — pessoal/educação apenas, síntese §0.4) **[EV]**.

## 6. Licença e proveniência (ação obrigatória)

- Gravações próprias: cessão FOSS por participante (tosse = voz identificável — cessão específica “voz para SFX em jogo FOSS”); ficha no manifesto (140) com hashes.
- Cliques CC0 eventuais: badge na página **[EV só após reabrir]**; até lá **[NV]**.
- 99Sounds/Sonniss: referência apenas (redistribuição isolada vedada **[EV]** 140 §6). Nenhum item dessas fontes entra cru como “tosse de pacote”.

## 7. Acessibilidade e localização

- Legendas §4 em pt-BR dentro da barra de legendas (≤2 linhas, direção+emissor — síntese §7.3); a janela de 5 s **nunca** se estende por acessibilidade (GDD §12.4) **[EV]** — mitigar com antecipação visual, não com tempo extra.
- Estados pendente/pronta/falha distinguíveis por número+forma+legenda, nunca só cor (GDD §12.4).
- Com áudio desligado, gás é legível pela barra vermelha + medidor de exposição + posição de expulsão.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Cliques 1/2/3 identificados em ordem em teste cego, mesmo em rajada <0,5 s.
- [ ] Hiss começa no tick da sinalização tardia e para no tick da expulsão (sincronia conferida em log).
- [ ] Tosse não soa cômica nem sofrida demais (revisão de escuta com 3 ouvintes, registro no manifesto).
- [ ] Legendas `[sincronia — N participantes]`/`[gás lacrimogêneo — tossindo]` no mesmo tick do sim.
- [ ] Mono, −1 dBTP; manifesto com cessões de voz versionadas.

## 9. Riscos, alternativas e pendências [NV]

- Gravar tosse convincente sem vieses (ex.: tosse “de cinema”) exige direção — orçamento de sessão **[NV]**.
- Hiss de spray real pode disparar gate de direitos de biblioteca se parecido demais com gravação comercial — manter gravação datada + sessão registrada como prova de origem.
