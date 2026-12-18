# 150 — Vozes de esforço, tosse e respiração

## Cabeçalho obrigatório

| Campo | Valor |
|---|---|
| ID / arquivo | 150__vozes-esforco-tosse-respiracao |
| Asset (pt-BR) | Vozes curtas neutras: esforço, tosse (gás), respiração de Fôlego baixo |
| Categoria | áudio |
| Onda de criação | bloco 140–157 (áudio) |
| Prioridade | P0 |
| Depende de | — (fundação vocal; precede 151, 156) |
| Bloqueia | 156 (assinaturas de tosse/respiração), 157 (medição do barramento de vozes) |
| Impacto no jogador | legibilidade de gameplay (estado de Fôlego/gás audível) · acessibilidade (par sonoro de 156) |
| Esforço estimado | M — curadoria CC0 por item + edição/corte; sem gravação na 1ª onda |
| Estado no repo hoje | ausente (nenhum `.ogg`/`.wav` no repo verificado em 12/12/2026) |

## 1. Objetivo e papel no jogo

O jogador ouve esforço ao carregar/construir/atacar, respiração pesada quando o
Fôlego está baixo e tosse quando atingido pelo gás lacrimogêneo da entrada
sincronizada fracassada (8 HP/s por 3 s, expulsão — síntese §5.1). São sons
**não-verbais**: nenhum fonema inteligível, nenhuma língua identificável.
Fallback greybox: silêncio nesses eventos — aceitável no protótipo, mas perde o
canal sonoro do estado (a redundância visual de 156 cobre a informação).

## 2. Direção

Timbre corporal seco e próximo, sem dramatização heroica: esforço curto (0,3–0,8 s),
respiração ritmada e audível sem virar gemido, tosse seca e repetível (o gás dura
3 s). Duas variantes de timbre por classe, rotuladas **VOZ-A** (grave) e **VOZ-B**
(agudo) — nunca associadas a função, etnia ou gênero como traço de personagem
(GDD §13.5: personagens definem-se pela função material).
LOCKS: zero fala inteligível; zero melodia; nenhuma tosse cômica/estereotipada.
EXCLUDES: grunhidos de fantasia, respiração sci-fi de respirador, vozes de
celebridade/dublador reconhecível, clipes com nome de doença no rótulo final.

## 3. Entregáveis (lista fechada)

| Arquivo | Conteúdo | Duração-alvo |
|---|---|---|
| `voz_esforco_a_01.ogg` … `_a_03.ogg` | esforço curto, timbre A (3 tomadas) | 0,3–0,8 s cada |
| `voz_esforco_b_01.ogg` … `_b_03.ogg` | esforço curto, timbre B (3 tomadas) | 0,3–0,8 s cada |
| `voz_respiracao_baixo_a_01.ogg` | respiração pesada contínua (Fôlego baixo) | loop 2–4 s sem costura audível ou one-shot 3 s |
| `voz_respiracao_baixo_b_01.ogg` | idem, timbre B | idem |
| `voz_tosse_gas_a_01.ogg` … `_a_03.ogg` | acessos de tosse seca (3–5 acessos) | 1,5–3 s cada |
| `voz_tosse_gas_b_01.ogg` … `_b_03.ogg` | idem, timbre B | 1,5–3 s cada |
| `voz_limpar_garganta_a_01.ogg` | pigarro pré-esforço (opcional, P1) | 0,4 s |

Masters WAV ficam fora do pacote (§11.1 da síntese); só os OGG acima embarcam.

## 4. Especificações técnicas

- Formato de embarque: **OGG Vorbis mono 96–128 kbps** (síntese §5) **[evidência
  do projeto, §5 da síntese]**. Pico **≤ −1 dBTP** (síntese §5 e §11.2 passo 10).
- Medição: `ebur128` com pico verdadeiro (ver 157) — one-shots curtos medem-se
  por pico/similaridade de curto prazo, não por LUFS integrado (157, §4).
- Fontes candidatas verificadas ao vivo: item CC0 de respiração feminina pesada
  da OwlStorm, página com selo "Creative Commons 0" e texto "You can copy,
  modify, distribute and perform the sound, even for commercial purposes" [EV]
  https://freesound.org/people/OwlStorm/sounds/151206/ ; busca filtrada por
  `license:"Creative Commons 0"` com item de tosse masculina (SoundDesignForYou,
  série [1]–[7]) [EV] https://freesound.org/search/?q=cough+freesound&f=license%3A%22Creative+Commons+0%22
- A FAQ do Freesound lista as três licenças correntes da plataforma (CC0, CC BY,
  CC BY-NC) e resume o CC0 como "pode fazer praticamente o que quiser com o som,
  inclusive vendê-lo, mas não pode alegar ser o autor" [EV]
  https://freesound.org/help/faq/

## 5. Caminho de produção

1. Curadoria CC0 no Freesound (filtro por licença **na página de cada item** —
   selo por som, nunca por busca): pool inicial = respiração pesada CC0 acima +
   série de tosses CC0 da busca acima.
2. Download com conta registrada (a FAQ exige login para baixar cada som) [EV]
   https://freesound.org/help/faq/ — registrar título/autor/URL/licença/data/hash
   no manifesto **antes** de copiar para o repo (síntese §11.2).
3. Edição (Audacity ou Reaper): cortar heads/tails, remover clique de boca
   exagerado, uniformizar RMS entre tomadas, exportar master WAV fora do pacote.
4. Alternativa de gravação própria (§5 deste briefing = mesmo plano de 151,
   sessão curta com 2 vozes voluntárias e cessão escrita): só se a curadoria CC0
   não cobrir tosse de timbre B. Custo tratado como risco em §9, sem valor aqui.
5. Greybox provisório: qualquer CC0 provisório entra como `estado: greybox` no
   manifesto e só vira `final` após revisão em engine (cliente minimizado).

## 6. Licença e proveniência (ação obrigatória)

- Só **CC0** nesta onda (síntese §5: filtrar CC0/CC BY por som; CC BY-NC fora).
- Por arquivo: snapshot datado da página do item em `LICENSES/`, campos do
  manifesto §11.1 (`fonte_url, autor, data_aquisicao, sha256, licenca_spdx:
  CC0-1.0, restricoes`) e crédito devido mesmo quando CC0 dispensa (crédito
  voluntário registrado, síntese §5).
- [NV] Licença de cada item candidato além dos dois verificados acima — confirmar
  selo na página no dia do download; busca filtrada **não** substitui a página.
- Direitos de voz, se houver gravação própria: cessão escrita específica (150 =
  não-verbal, uso em jogo, território/mídia irrestritos no projeto) — modelo em
  151 §5/§6; sem cessão, o arquivo não entra.

## 7. Acessibilidade e localização

- Legenda equivalente obrigatória por 156: `[tossindo — gás lacrimogêneo]`,
  `[respiração pesada — Fôlego baixo]`, `[esforço]` — ver tabela de 156.
- Sem texto falado: acessibilidade independe de idioma; pt-BR só nas legendas.
- Volume-barramento de vozes com teto próprio (157) para não mascarar os beds.

## 8. QA — critérios de aceitação

- [ ] Cada OGG com linha no manifesto + snapshot de licença datado arquivado.
- [ ] `ebur128 peak=true`: TPK ≤ −1 dBTP em todos os arquivos (157).
- [ ] Audição em engine: tosse audível sobre o bed da ilha sem estourar; nenhuma
  fala inteligível detectável em audição cega por 2 revisores.
- [ ] Nomes VOZ-A/VOZ-B (sem rótulo de gênero/etnia) nos arquivos e no manifesto.

## 9. Riscos, alternativas e pendências [NV]

- **Risco de curadoria:** CC0 de tosse timbre-B pode não existir com qualidade —
  fallback = gravação própria curta (plano de 151) ou pitch-shift ±10% de A
  (registrar edição e novo hash; som derivado de CC0 pode ser redistribuído
  como CC0/CC BY/CC BY-NC pela tabela da FAQ [EV] https://freesound.org/help/faq/).
- **Custo como risco (gravação):** [NV] valor de sessão/edição — orçar antes de
  decidir gravar; este briefing **não** estima preço.
- Pendência: duração real das tomadas CC0 escolhidas só após download [NV].
