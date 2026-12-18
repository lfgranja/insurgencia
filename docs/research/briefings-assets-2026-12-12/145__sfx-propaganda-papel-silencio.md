# 145 — SFX de Propaganda: papel no ar e silêncio da conversão

| Campo | Valor |
|---|---|
| ID / arquivo | 145__sfx-propaganda-papel-silencio |
| Asset (pt-BR) | Efeitos sonoros de Propaganda (papel sacudindo/folheando) + silêncio de conversão (mixagem) |
| Categoria | áudio |
| Onda de criação | bloco 140 |
| Prioridade | P0 |
| Depende de (IDs) | 140 |
| Bloqueia (IDs) | 144 (arquétipo papel) |
| Impacto no jogador | legibilidade (conversão lida como silêncio, não como explosão) / identidade |
| Esforço estimado | S — 4 arquivos de papel; o “efeito” principal é ducking, não arquivo |
| Estado no repo hoje | ausente — `propaganda` existe no sim (120 ticks); sem som (síntese §0.2) **[EV]** |

## 1. Objetivo e papel no jogo

Dois sons, um deles é ausência: (a) papel sacudindo/folheando no arremesso da Propaganda do Intelectual (W, 0,5 s, GDD §10.2 **[EV]**; no sim: exposição `propaganda` 120 ticks = 4 s p/ converter Súdito, reversão 90 ticks = 3 s **[EV sim]**); (b) **conversão = ducking de vozes/combate por 2 s** — “a recompensa sonora é o silêncio” (GDD §13.4 **[EV]**; síntese §5.1/§6: silêncios são mixagem, não arquivo). Liga aos comandos `propaganda`/`propaganda_no` do sim. Sem (a), o gesto é mudo; sem (b), a conversão soa igual a qualquer dano. Fallback greybox: folhas-mesh visuais (síntese §4) sem camada sonora.

## 2. Direção

- **Timbre:** papel jornal barato sacudido/folheado de perto; folhas pousando sem “mágica” de confete.
- **LOCKS:** o silêncio de conversão é **mixagem** (ducking ≤0,5 s até o fundo, GDD §13.4 [HIPÓTESE] ** [EV]**) — proibido entregar um “arquivo de silêncio 2 s” como solução.
- **EXCLUDES:** aplauso de estádio, coro, sino de libertação, paper-sparkle de desenho, voz de megafone genérica estrangeira como “neutra” (multidão pt-BR grava-se — síntese §5.1).

## 3. Entregáveis (lista fechada)

| # | Arquivo (proposto) | Duração alvo | Tipo |
|---|---|---|---|
| 1 | `papel_sacudir_01..02.ogg` | 0,40–0,70 s cada | one-shot mono (cast/arremesso) |
| 2 | `papel_folhear_01..02.ogg` | 0,60–1,00 s cada | one-shot mono (distribuição) |
| 3 | `papel_pousar.ogg` | 0,30–0,50 s | one-shot mono (pouso das folhas) |
| 4 | — (silêncio de conversão) | 2 s de ducking | **mixagem, sem arquivo** (legenda obrigatória) |

Total: 5 arquivos + 1 comportamento de mixagem.

## 4. Especificações técnicas

- **Formato:** OGG Vorbis mono 96–128 kbps; master WAV fora do pacote (síntese §5). `.ogg` padrão do `AudioLoader` 0.20.1 **[EV]** https://docs.rs/bevy_audio/0.20.1/bevy_audio/struct.AudioLoader.html .
- **Loop:** nenhum nos arquivos; o loop afetado é o de combate/ambiente, que recebe ducking (implementação = `audio-design`).
- **Duração:** §3; ducking de 2 s a partir da conversão (120 ticks), com retorno à reversão (90 ticks) audível como retomada — sem sting.
- **Loudness:** pico ≤ −1 dBTP; papel abaixo da voz de comando, acima do bed (hierarquia = `audio-design`).
- **Legenda:** `[papel sacudindo]`, `[a multidão silencia por 2 s]` (modelo da síntese §5.2) **[EV]**.

## 5. Caminho de produção

1. **Freesound CC0 verificado [EV] — “Paper” de Breviceps:** badge **Creative Commons 0** na página; 1,056 s, estéreo, 44,1 kHz/16 bit (fonte a fatiar/mono) — https://freesound.org/people/Breviceps/sounds/447932/ .
2. **Freesound CC0 verificado [EV] — “Crumpling Paper” de OwlStorm:** badge **Creative Commons 0**; 2,188 s, estéreo (descartar o amassar — usar só trechos de folhear/pousar, se limpos) — https://freesound.org/people/OwlStorm/sounds/151231/ . Nota da página: “All my sounds are now CC0” **[EV]**.
3. Alternativa/gravação própria de panfletos reais (papel jornal pt-BR) — preferível se o timbre CC0 soar “papel de escritório estrangeiro” **[NV decisão pós-escuta]**.
4. Ducking: spike de `audio-design` (ganho do bus de combate → 0 em ≤0,5 s por 2 s). BBC fora.

## 6. Licença e proveniência (ação obrigatória)

- Breviceps 447932 e OwlStorm 151231: **CC0 confirmado no badge da página de cada som [EV]** — registrar autor/URL/data/hash em 140. CC0 dispensa crédito, mas o manifesto guarda a ficha mesmo assim (rastreabilidade de fork).
- Trechos descartados (amassar) registrados como edição — derivado não pode fingir ser o arquivo original.
- Gravação própria: cessão FOSS. 99Sounds/Sonniss: referência apenas (140 §6).

## 7. Acessibilidade e localização

- Legendas §4 obrigatórias: a conversão precisa ser legível **sem** ouvir o silêncio — `[a multidão silencia por 2 s]` + troca visual de faixa do Súdito (síntese §4) **[EV]**.
- Silêncio nunca é o único canal: conversão também muda comportamento visual (para de atacar, recebe/distribui papel).
- Termos estrangeiros glossados na 1ª ocorrência; vozes de multidão em pt-BR quando gravadas (síntese §5.1) **[EV]**.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Sacudir/folhear/pousar distinguíveis entre si em teste cego.
- [ ] Conversão = queda audível do combate em ≤0,5 s, retorno sem pop/click após ~2 s.
- [ ] Nenhum arquivo de “silêncio” embarcado (ducking conferido no bus, não na pasta).
- [ ] Legenda `[a multidão silencia por 2 s]` sincroniza com o ducking (mesmo tick do sim).
- [ ] Mono, −1 dBTP, durações §3; manifesto completo dos dois CC0.

## 9. Riscos, alternativas e pendências [NV]

- OwlStorm 151231 é amassar, não folhear — se nenhum trecho servir, fica só Breviceps + gravação própria **[NV trecho]**.
- Ducking em Bevy 0.20.1 (bus/volume por sink) é spike de `audio-design` — API de volume existe (`Volume`/`GlobalVolume` **[EV]** https://docs.rs/bevy_audio/0.20.1/bevy_audio/ ), roteiro de ducking **[NV]**.
