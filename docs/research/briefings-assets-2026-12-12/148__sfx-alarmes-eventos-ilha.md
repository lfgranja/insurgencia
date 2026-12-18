# 148 — SFX de alarmes e eventos de ilha (conversão, reconquista, autogestão, sabotagem)

| Campo | Valor |
|---|---|
| ID / arquivo | 148__sfx-alarmes-eventos-ilha |
| Asset (pt-BR) | Efeitos sonoros de eventos de ilha (alarme, swell→silêncio, aplauso contido, parada de máquina) |
| Categoria | áudio |
| Onda de criação | bloco 140 |
| Prioridade | P0 (alarmes) / P1 (autogestão completa) |
| Depende de (IDs) | 140, 145 (ducking de conversão) |
| Bloqueia (IDs) | 144 (Greve Geral/Boicote reutilizam alarmes) |
| Impacto no jogador | legibilidade macro (estado da ilha ouvido à distância) / identidade |
| Esforço estimado | M — 2 alarmes CC0 + 1 swell composto + mixagem; aplauso = gravar contido |
| Estado no repo hoje | ausente — estados de ilha existem no sim/HUD-texto; sem som (síntese §0.2/§3.6) **[EV local]** |

## 1. Objetivo e papel no jogo

O estado da ilha anuncia-se sem abrir o mapa: **convertida** = inchaço sonoro que resolve em silêncio+papel; **reconquistada** = alarme distante; **autogestão** (pulso de 30 s, síntese §4/§6) = camadas das ilhas + aplauso contido, sem orquestra; **sabotagem completa** = ganho do loop da máquina → 0 (parada audível). Liga aos eventos do sim (`origin/dev`: controle de ilha 300 ticks de presença convertida = 10 s **[EV sim]**; ações `atacar_no`/`propaganda_no`/`intentar_critico_ilha_meio` **[EV]**) e ao GDD §13.3 (alarme da Floresta quando o 2º aliado entra; zumbido industrial cessa na sabotagem concluída) **[EV]**. Sem isto, quem está no Delta não sabe da reconquista no mapa. Fallback greybox: placa-obelisco de estado + banner HUD (síntese §3.6), som mudo.

## 2. Direção

- **Timbre:** alarme = sirene industrial curta e localizada (2 fontes CC0 — síntese §5.1), nunca sirene de ambulância/policia reconhecível; swell = acúmulo de camadas diegéticas (vozes+papel+máquinas) que **desaba em silêncio**; aplauso = palmas contidas de assembleia (sem estádio).
- **LOCKS:** nenhum sting orquestral/melódico (GDD §13.4 **[EV]**); conversão e sabotagem resolvem em **ausência** de som — proibido selar com acorde.
- **EXCLUDES:** fanfarra de vitória, sino de igreja como recompensa, multidão eufórica estrangeira de stock, klaxon urbano contínuo.

## 3. Entregáveis (lista fechada)

| # | Arquivo (proposto) | Duração alvo | Tipo |
|---|---|---|---|
| 1 | `alarme_industrial_01.ogg` | 1,5–2,5 s | one-shot mono (curto, localizável) |
| 2 | `alarme_industrial_02.ogg` | 1,5–2,5 s | one-shot mono (variante) |
| 3 | `ilha_convertida_swell.ogg` | 2,0–3,0 s | one-shot estéreo→silêncio (composto diegético) |
| 4 | `ilha_reconquistada_alarme.ogg` | 1,0–2,0 s | one-shot mono (distante, filtrado) |
| 5 | `autogestao_pulso.ogg` | 2,0–4,0 s | camada diegética (máquinas+papel, sem melodia) |
| 6 | `aplauso_contido.ogg` | 2,0–3,0 s | one-shot estéreo (palmas contidas) |
| 7 | — (sabotagem = ganho→0) | — | **mixagem, sem arquivo** (legenda `[máquinas param]`) |

Total: 6 arquivos + 1 comportamento de mixagem.

## 4. Especificações técnicas

- **Formato:** OGG Vorbis; alarmes mono 96–128 kbps; swell/pulso/aplauso estéreo 128–160 kbps (síntese §5). `.ogg` padrão do `AudioLoader` 0.20.1 **[EV]** https://docs.rs/bevy_audio/0.20.1/bevy_audio/struct.AudioLoader.html .
- **Loop:** nenhum arquivo novo em loop; o loop **afetado** é o da máquina (ganho→0 na sabotagem — mixagem/`audio-design`).
- **Duração:** alarmes curtos p/ não virar trilha; swell de 2–3 s alinhado ao tick da conversão (controle de ilha 300 ticks **[EV sim]**).
- **Loudness:** pico ≤ −1 dBTP; alarme distante com passagem baixa simulada na edição (declarada), sem estourar no pico próximo.
- **Legenda:** `[alarme — ilha reconquistada]`, `[ilha convertida]`, `[máquinas param]`, `[aplauso contido — autogestão]`.

## 5. Caminho de produção

1. **Alarmes CC0 por som [NV item]:** síntese §5.1 registra “alarme Industrial (2 fontes CC0)” verificados na pesquisa-mestra — nesta onda, **nenhum item específico foi reaberto**; abrir as páginas, confirmar badge CC0/BY por som, registrar em 140 antes do download. Sem reabertura, tudo **[NV]**.
2. **Swell convertido:** compor de camadas já fichadas (papel 145 + vozes pt-BR gravadas + bed da ilha) — edição própria sobre material licenciado.
3. **Aplauso contido:** gravar (palmas reais contidas, cessão FOSS) — stock de estádio é EXCLUDE.
4. Parada de sabotagem: automação de ganho no spike de `audio-design` (fade ~0,5 s, espelhando o ducking de 145).
5. Greybox: banner+placa visual, sem alarme. BBC fora expressamente.

## 6. Licença e proveniência (ação obrigatória)

- Alarmes: só entram com badge CC0/BY confirmado **na página de cada som** (FAQ Freesound **[EV]** https://freesound.org/help/faq/ ); CC BY-NC/fora. Até reabrir: **[NV]**.
- Swell composto: herda fichas das camadas + edição descrita (140) — derivado novo, hash novo.
- Aplauso gravado: cessão FOSS. 99Sounds/Sonniss: referência de timbre apenas (redistribuição vedada **[EV]** — 140 §6).

## 7. Acessibilidade e localização

- Legendas §4 pt-BR obrigatórias: alarme ouvido à distância precisa de texto equivalente p/ quem não ouve (`[alarme — ilha reconquistada]`) + redundância no mapa (forma+rótulo por estado, síntese §3.6) **[EV]**.
- Silêncio de conversão/sabotagem legível visualmente (bandeira desfraldada, máquina parada — síntese §3.6/§3.2).
- Glossa de termos na 1ª ocorrência.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Alarme industrial reconhecido como **industrial**, não como sirene de emergência real (teste cego).
- [ ] Swell resolve em silêncio audível (sem acorde/fanfarra no rabo).
- [ ] Sabotagem: loop zera sem click/pop em ≤0,5 s; legenda `[máquinas param]` no mesmo tick.
- [ ] Aplauso contido ≠ estádio (revisão de escuta registrada).
- [ ] Mono/estéreo e −1 dBTP §4 conferidos; manifesto com badges CC0/BY por alarme.

## 9. Riscos, alternativas e pendências [NV]

- Alarmes CC0 verificados na síntese-mestra não foram reabertos por ID nesta onda **[NV]** — primeiro passo da implementação é a reabertura.
- Swell pode vazar melodia se as camadas tiverem altura definida — compor só de ruído/papel/voz, sem notas.
