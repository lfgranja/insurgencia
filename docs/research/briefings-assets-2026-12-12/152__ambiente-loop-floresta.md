# 152 — Ambiente (loop) da Floresta

## Cabeçalho obrigatório

| Campo | Valor |
|---|---|
| ID / arquivo | 152__ambiente-loop-floresta |
| Asset (pt-BR) | Bed ambiente da Floresta (Ilhas da Autossuficiência, Rota Superior) |
| Categoria | áudio |
| Onda de criação | bloco 140–157 (áudio) |
| Prioridade | P0 |
| Depende de | 151 (camada vocal opcional — aqui não se aplica), 157 (medição) |
| Bloqueia | 156 (linhas de legenda do bed/alerta), mixagem da Rota Superior |
| Impacto no jogador | identidade da rota · imersão · legibilidade (alarme se destaca do bed) |
| Esforço estimado | M — curadoria CC0 + costura de loop 45–60 s |
| Estado no repo hoje | ausente |

## 1. Objetivo e papel no jogo

Room tone da Floresta enquanto o jogador está na ilha: aves distantes e vento em
folhagem, conforme os elementos sonoros do GDD §13.3 ("passos em terra batida,
estalo de galho, respiração; alarme de forças de segurança quando um segundo
aliado entra"). É o *stem A* diegético (síntese §6): ambiente, não trilha.
Ausente, a ilha soa vazia e o alarme de segurança perde o contraste que o
torna legível. Fallback greybox: bed CC0 provisório sem costura fina.

## 2. Direção

Paleta sonora §13.3 [HIPÓTESE]: verde-água/terracota/cinza-pedra têm eco em
vento morno, aves esparsas e **nada percussivo**. Máx. **2 camadas/ilhas**
(síntese §6): camada 1 = vento/folhagem contínuo; camada 2 = aves ocasionais.
LOCKS: sem riacho protagonista (não confundir com Delta), sem insetos em
primeiro plano, sem "floresta mágica" (sem sino de fantasia — o apito-sino da
Floresta é one-shot diegético de 156, não parte do bed).
EXCLUDES: alarme dentro do bed (é evento, 156), voz humana, efeitos de fauna
ameaçadora (fauna é outro ID).

## 3. Entregáveis (lista fechada)

| Arquivo | Conteúdo | Duração |
|---|---|---|
| `ambiente_floresta_manha.ogg` | camada 1+2 misturadas (loop) | 45–60 s |
| `ambiente_floresta_manha_camada1_vento.ogg` | stem vento/folhagem (loop) | 45–60 s |
| `ambiente_floresta_manha_camada2_aves.ogg` | stem aves esparsas (loop) | 45–60 s |
| `ambiente_floresta_noite.ogg` | variante noite: vento + grilos distantes (loop) | 45–60 s |
| `ambiente_floresta_noite_camada1_vento.ogg` | stem noite camada 1 | 45–60 s |
| `ambiente_floresta_noite_camada2_grilos.ogg` | stem noite camada 2 | 45–60 s |

Noite é **P2** na síntese §5.1 ("noite/chuva (P2)") — entregue só se houver
variante dia/noite no cliente; manhã é o P0.

## 4. Especificações técnicas

- **OGG Vorbis estéreo 128–160 kbps**, loop 45–60 s (síntese §§5–6); pico
  **≤ −1 dBTP**; stems separados permitem cruzamento por volume (fade 2 s,
  síntese §6) sem plugin novo.
- Candidatos CC0 verificados ao vivo: "Ambiance_Forest (Birds, wind)" declara
  na página "My sounds are shared under the CC 0 License" (48 kHz, 24-bit,
  estéreo) [EV] https://freesound.org/people/KaleidacousticsAudio/sounds/627064/ ;
  "Forest birds - ambient seamless loop" declara "I set the license to CC0" e
  foi feito como loop contínuo para jogo [EV]
  https://freesound.org/people/Magnesus/sounds/723913/
- [NV] Selo CC0 do item Nox_Sound "Ambiance_Natural_Forest_Birds_Wind_Loop"
  (29,9 s, estéreo) — candidato, confirmar na página antes de qualquer uso [EV
  quanto à existência/duração via busca] https://freesound.org/people/Nox_Sound/sounds/570492/
- Medição/QA de loudness: 157 (`ebur128`/`loudnorm`) [EV]
  https://ffmpeg.org/ffmpeg-filters.html

## 5. Caminho de produção

1. Curadoria CC0 por item (selo na página): 1 gravação longa de vento/aves +
   1 fonte de aves esparsas (ou o loop contínuo já costurado acima).
2. Registrar no manifesto **antes** da cópia (síntese §11.2 passo 1–3), com
   snapshot datado da licença.
3. Edição: escolher trecho sem avião/voz, costurar loop de 45–60 s (crossfade
   interno), separar stems camada1/camada2, master WAV fora do pacote.
4. Variante noite (P2): reusar camada de vento escurecida (−EQ) + grilos CC0
   distantes; nunca simples "volume −6 dB" da manhã.
5. Greybox até revisão em engine: bed provisório marcado `estado: greybox`.

## 6. Licença e proveniência (ação obrigatória)

- Somente **CC0** (preferencial) ou CC BY com crédito exato arquivado; CC BY-NC
  fora (síntese §5). Campos §11.1 completos por arquivo + `LICENSES/` datado.
- Edições geram novo hash e nota de edição no manifesto (síntese §11.2 passo 3).
- [NV] Licenças dos itens candidatos não verificados acima nesta onda.

## 7. Acessibilidade e localização

- Bed não carrega informação de gameplay: sem legenda de eventos (o alarme é
  evento de 156 com legenda própria).
- Gatilho de variação manhã/noite, se existir, é redundante com a iluminação
  (forma+cor) — nunca só por som (GDD §12.4).

## 8. QA — critérios de aceitação

- [ ] Loop sem costura audível (teste: 3 repetições, 2 ouvintes).
- [ ] ≤2 camadas audíveis simultâneas; alarme de segurança sobressai ≥ coro do bed.
- [ ] TPK ≤ −1 dBTP (`ebur128 peak=true`, 157); manifesto completo por arquivo.
- [ ] Volume do bed ≤ barramento de ambiente em 157 nas duas variantes.

## 9. Riscos, alternativas e pendências [NV]

- Gravações europeias (candidatos BE/PL) trazem aves não-BR — risco de fauna
  "errada" [NV audição]: mitigar separando camada de aves (pode ficar mínima)
  e priorizando vento; se incomodar, regravar vento local (plano de 151).
- Variante noite sem uso no cliente = arquivo morto: só produzir com gatilho
  visual confirmado no cliente.
