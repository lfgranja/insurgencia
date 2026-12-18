# 141 — SFX de movimento: passos, roupa e respiração

| Campo | Valor |
|---|---|
| ID / arquivo | 141__sfx-movimento-passos-respiracao |
| Asset (pt-BR) | Efeitos sonoros de movimento (passos por superfície, roupa, respiração) |
| Categoria | áudio |
| Onda de criação | bloco 140 |
| Prioridade | P0 |
| Depende de (IDs) | 140 |
| Bloqueia (IDs) | — (base p/ escuta espacial de 144/147) |
| Impacto no jogador | legibilidade (superfície indica ilha/rota) / imersão |
| Esforço estimado | M — pools curtos + fatiamento; respiração de Fôlego-baixo pede gravação própria |
| Estado no repo hoje | ausente — sem áudio no cliente procedural (síntese §0.2) **[EV local]** |

## 1. Objetivo e papel no jogo

O jogador ouve o próprio deslocamento e o de aliados próximos: passos por superfície (terra/pedra/madeira/poça/lama — síntese §5.1), arrastar de roupa e respiração quando o **Fôlego** está baixo. Liga ao comando `mover` do sim (`origin/dev`: `ACOES_PERMITIDAS`) e ao movimento 4 m/s do GDD §12.2 **[EV]**. Sem isto, o deslocamento é mudo e a diferenciação material das rotas (GDD §13.3: “passos em terra batida” na Floresta, “passos em calçamento” na Cidade) **[EV]** desaparece. Fallback greybox: nenhum passo (silêncio) — nunca bip sintético musical.

## 2. Direção

- **Timbre:** seco, próximo, sem reverb de caverna; cada pool soa como o material nomeado, não como “passo genérico”.
- **LOCKS:** passos são eventos discretos por passada (não loop contínuo de caminhada); volume cai com distância (espacialização é `audio-design`).
- **EXCLUDES:** botas de cavaleiro/medieval, salto-tech sci-fi, lama com splash de desenho animado, respiração de pânico/corrida atlética. Sem referência a artista vivo.

## 3. Entregáveis (lista fechada)

| # | Arquivo (proposto) | Duração alvo | Tipo |
|---|---|---|---|
| 1 | `passo_terra_01..04.ogg` | 0,15–0,35 s cada | one-shot mono |
| 2 | `passo_pedra_01..04.ogg` | 0,12–0,30 s cada | one-shot mono |
| 3 | `passo_madeira_01..04.ogg` | 0,12–0,30 s cada | one-shot mono |
| 4 | `passo_poca_01..03.ogg` | 0,30–0,60 s cada | one-shot mono |
| 5 | `passo_lama_01..03.ogg` | 0,30–0,60 s cada | one-shot mono |
| 6 | `roupa_passada_01..02.ogg` | 0,20–0,40 s cada | one-shot mono (opcional, P1) |
| 7 | `respiracao_folego_baixo_01..02.ogg` | 1,5–2,5 s cada | one-shot mono, c/ fade |
| 8 | `expiracao_02.ogg` (fecho) | 0,8–1,5 s | one-shot mono |

Total: 22 arquivos. Pools com ≥3 variantes p/ não repetir o mesmo passo duas vezes seguidas (regra de implementação).

## 4. Especificações técnicas

- **Formato:** OGG Vorbis mono 96–128 kbps (síntese §5); master WAV 48 kHz fora do pacote. `bevy_audio` 0.20.1 carrega `.ogg` por padrão (`bevy/vorbis` default) **[EV]** https://docs.rs/bevy_audio/0.20.1/bevy_audio/struct.AudioLoader.html .
- **Loop:** nenhum — passos são one-shots disparados por evento de passada; loop contínuo criaria dessincronia com `mover`.
- **Duração:** conforme §3; respiração é a mais longa por natureza (ciclo inspirar/expirar).
- **Loudness:** pico ≤ −1 dBTP; mono com loudnorm por arquivo (síntese §11.2). Passos abaixo da voz/UI na hierarquia (mixagem = `audio-design`).
- **Legenda:** passos do jogador **não** geram legenda contínua (ruído); geram apenas o alerta de respiração (§7).

## 5. Caminho de produção

1. **Terra/pedra — Kenney RPG Audio [EV]:** pacote de 50 assets CC0 com tags `foley/footstep` — https://kenney.nl/assets/rpg-audio . Fatiar pools, mono, -1 dBTP.
2. **Cascalho/terra — Freesound CC0 verificado [EV]:** “FOOTSTEP IN GRAVEL” de SamuelGremaud, badge **Creative Commons 0** confirmado na página (47,868 s, estéreo, 48 kHz/32 bit — fonte a fatiar, não a embarcar inteira) — https://freesound.org/people/SamuelGremaud/sounds/429182/ .
3. **Madeira — candidatos [NV até reabrir]:** buscas PT/ES encontraram “quick steps on wood floor 1”/FOSSarts e “PASOS SOBRE MADERA”/SAUL92 declarados CC0 em snippet — **não reabertos nesta onda = [NV]**; abrir a página e confirmar o badge antes de qualquer download.
4. **Poça/lama:** gravação própria (microfone em área externa; captação de voz/ambiente própria, cessão FOSS registrada) ou pool CC0 equivalente **[NV item]**.
5. **Respiração:** gravar (não usar voz de desconhecido sem cessão) — 2 ciclos completos, cortar 01/02 + fecho. **BBC expressamente fora** (síntese §0.4).
6. Greybox até lá: vazio silencioso (sem placeholder musical).

## 6. Licença e proveniência (ação obrigatória)

- Kenney RPG Audio: CC0, sem atribuição obrigatória **[EV]** https://kenney.nl/support .
- Freesound 429182: badge **Creative Commons 0** na página **[EV]**; registrar autor/URL/data/hash no manifesto (140).
- Itens de busca não reabertos permanecem **[NV]** — proibido citá-los como disponíveis.
- Gravação própria: cessão escrita FOSS + ficha no manifesto; voz de terceiros sem cessão = fora.
- 99Sounds/Sonniss: apenas referência de timbre; seus arquivos **não** entram crus no repo (vedação de redistribuição isolada) **[EV]** — ver 140 §6.

## 7. Acessibilidade e localização

- Legenda única do conjunto: `[respiração pesada — fôlego baixo]` quando a respiração dispara; passos sem legenda, substituídos visualmente por indicador de Fôlego (forma+número, nunca só cor — GDD §12.4).
- Aviso de Fôlego-baixo também é visual (barra/pips do HUD, síntese §7.3): desligar o áudio não apaga a informação.

## 8. QA — critérios de aceitação (checáveis)

- [ ] 5 superfícies audívelmente distintas em teste cego (sem legenda): terra≠pedra≠madeira≠poça≠lama.
- [ ] Nenhum passo repete identicamente 2× seguidas (pool rotativo conferido em log).
- [ ] Pico ≤ −1 dBTP e mono confirmados por arquivo; duração dentro da faixa §3.
- [ ] Respiração dispara só abaixo do limiar de Fôlego definido no HUD (sem vazar p/ Fôlego cheio).
- [ ] Linhas completas no manifesto (140) c/ badge+hash por pool.

## 9. Riscos, alternativas e pendências [NV]

- Pool Freesound longo (47 s) exige fatiamento cuidadoso p/ não vazar aves de fundo no passo — editar ou descartar trechos.
- Candidatos madeira PT/ES **[NV]**: se o badge não confirmar CC0/BY aceitável, gravar; não importar de agregador-espelho.
- Ritmo de passada vs. velocidade 4 m/s do sim: cadência final é decisão de `audio-design`/spike, não deste briefing.
