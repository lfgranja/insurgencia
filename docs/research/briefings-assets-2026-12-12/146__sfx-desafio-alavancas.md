# 146 — SFX do Desafio das Alavancas: clique, tríade 1-2-3 e reset surdo

| Campo | Valor |
|---|---|
| ID / arquivo | 146__sfx-desafio-alavancas |
| Asset (pt-BR) | Efeitos sonoros do Desafio das Três Alavancas (clique por posição + confirmação + erro) |
| Categoria | áudio |
| Onda de criação | bloco 140 |
| Prioridade | P0 |
| Depende de (IDs) | 140 |
| Bloqueia (IDs) | — |
| Impacto no jogador | legibilidade máxima (progresso 1/3, 2/3, 3/3 ouvido sem olhar) |
| Esforço estimado | S — 1 clique fatiado em 3 pitches + 2 fechos |
| Estado no repo hoje | ausente — desafio existe no sim; sem malha/som final (síntese §3.4) **[EV local]** |

## 1. Objetivo e papel no jogo

Cada alavanca correta soa um degrau mais alto (tríade ascendente pitch +0/+2/+4 semitons, síntese §5.1), o erro soa surdo e o conjunto soa como trava liberada. Liga ao comando `sinalizar_alavanca` do sim `origin/dev` **[EV]**: 3 alavancas em ordem crescente de `id`, janela 240 ticks (8 s), erro = reset com lockout 60 ticks (2 s), orçamento total 1350 ticks (45 s), alcance 2 m **[EV sim]**. O jogador ouve “acertei a 2ª” sem olhar p/ a placa — redundância deliberada do contador visual. Ausente: sequência vira tarefa de memória visual pura. Fallback greybox: entalhe I/II/III + barra visual (síntese §3.4), som mudo.

## 2. Direção

- **Timbre:** alavanca metálica industrial — clique com corpo (mola+trava), não clique de mouse.
- **LOCKS:** mesma fonte fatiada nos 3 degraus (pitch é a informação); erro é timbre diferente (surdo, não “pitch errado”); confirmação final é trava, não fanfarra.
- **EXCLUDES:** matraca de slot, sino de acerto arcade, trinca musical de puzzle, clique sci-fi.

## 3. Entregáveis (lista fechada)

| # | Arquivo (proposto) | Duração alvo | Tipo |
|---|---|---|---|
| 1 | `alavanca_clique_1.ogg` | 0,08–0,15 s | one-shot mono (pitch base) |
| 2 | `alavanca_clique_2.ogg` | 0,08–0,15 s | one-shot mono (+2 semitons) |
| 3 | `alavanca_clique_3.ogg` | 0,08–0,15 s | one-shot mono (+4 semitons) |
| 4 | `alavanca_confirmacao.ogg` | 0,30–0,50 s | one-shot mono (trava liberada, 3/3) |
| 5 | `alavanca_erro_reset.ogg` | 0,25–0,40 s | one-shot mono (surdo, cascata) |

Total: 5 arquivos. Degraus 2–3 são derivados declarados do arquivo 1 (edição no manifesto).

## 4. Especificações técnicas

- **Formato:** OGG Vorbis mono 96–128 kbps; master WAV fora do pacote (síntese §5). `.ogg` padrão do `AudioLoader` 0.20.1 **[EV]** https://docs.rs/bevy_audio/0.20.1/bevy_audio/struct.AudioLoader.html .
- **Loop:** nenhum. **Duração:** §3 — cliques curtos p/ não mascarar a ordem em sequência rápida (jogador pode acionar em <1 s de intervalo).
- **Loudness:** pico ≤ −1 dBTP; os 3 degraus equiparados em loudness (só o pitch muda). Erro ≤ ganho dos acertos (não punir o ouvido).
- **Legenda:** `[alavanca — 1 de 3]`, `[alavanca — 2 de 3]`, `[alavancas — 3 de 3]`, `[alavancas reiniciadas]` (modelo síntese §5.2) **[EV]**.

## 5. Caminho de produção

1. **Gravação própria preferível:** alavanca/caixa escolar de metal real a 2 m de distância de escuta (gravar perto, mixar p/ a distância no spike) — cessão FOSS.
2. Pool CC0 de clique metálico **[NV item]**: nenhum item Freesound de alavanca foi reaberto nesta onda; buscas EN/PT/ES cobriram passos/papel — abrir página + badge CC0/BY antes de baixar qualquer clique candidato. Kenney Impact (CC0 **[EV]** https://kenney.nl/assets/impact-sounds ) é fonte de clique-corpo aceitável se o timbre for industrial, não de interface.
3. Derivação dos degraus em editor (pitch shift declarado), não em runtime — derivado auditável (140).
4. Greybox: silêncio + entalhe visual até o clique passar no QA. BBC fora.

## 6. Licença e proveniência (ação obrigatória)

- Gravação própria: cessão FOSS + ficha (fonte, editor, pitch de cada derivado, hashes).
- Pool Kenney/Freesound eventual: badge na página do pacote/som **[EV só após reabrir]** — até lá **[NV]**.
- 99Sounds/Sonniss: referência de timbre apenas; vedada redistribuição isolada do arquivo **[EV]** (140 §6).

## 7. Acessibilidade e localização

- Legendas §4 em pt-BR sincronizadas ao contador “N/3” visual — desligar o áudio mantém a sequência legível por forma+número (GDD §12.4) **[EV]**.
- Erro também é visual (placa vermelha + reset em cascata, síntese §3.4); o som surdo é redundância.
- Glossa de termos na 1ª ocorrência no material final.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Teste cego: ordem 1→2→3 identificada só pelo pitch (sem olhar).
- [ ] Erro distinguível de acerto em ≤1 audição (surdo ≠ degrau baixo).
- [ ] Confirmação final ≠ clique 3 isolado (trava audível).
- [ ] Mono, −1 dBTP, durações §3; manifesto com derivação de pitch declarada.
- [ ] Legenda aparece no mesmo tick do avanço/reset do sim.

## 9. Riscos, alternativas e pendências [NV]

- Pitch shift ±4 semitons pode soar “chipmunk” se a fonte tiver corpo vocal/madeira — escolher fonte metálica seca **[NV fonte]**.
- Se nenhum clique CC0 servir, gravação própria é o caminho (não importar de agregador sem badge).
