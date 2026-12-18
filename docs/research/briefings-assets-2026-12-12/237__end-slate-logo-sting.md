# 237__end-slate-logo-sting — End slate e logo sting

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 237__end-slate-logo-sting |
| Asset (pt-BR) | Vinheta de logo (sting) + end slate reutilizável em 16:9, 9:16 e 1:1 |
| Categoria | vídeo |
| Onda de criação | bloco 229–239 (entregáveis externos de vídeo) |
| Prioridade | P0 |
| Depende de (IDs) | 001–002 (marca/logo travada + lockups) |
| Bloqueia (IDs) | 229, 230, 231, 232, 239 |
| Impacto no jogador | identidade (assinatura final de todo vídeo do projeto) |
| Esforço estimado | S — composição Hyperframes a partir do SVG-mestre da marca |
| Estado no repo hoje | ausente — `icon.svg` da raiz é ícone legado do Godot, não é logo (§0.2 da síntese) |

## 1. Objetivo e papel no jogo

Assinatura padronizada que fecha trailer, teasers, clips e devlogs:
sting curto de forma (3 ilhas + pontes → centro, direção da marca da síntese
§8.4) seguido de end slate com logo + INSURGÊNCIA legíveis por ≥2 s. Sem ele,
cada vídeo inventor uma despedida e a marca não se fixa.

## 2. Direção (visual/sonora/de conteúdo)

Sting geométrico e material: ilhas/pontes desenhadas por linha (sem magia,
sem aura), pouso no símbolo da marca; sem personagem, sem texto corrido.
End slate: fundo da paleta neutra/gesso (Ilha Central, GDD §13.3 [HIPÓTESE]),
logo cor sobre fundo claro e reverso sobre escuro, nome em Oswald (síntese
§7.1). Som opcional: clique seco de metal/papel (diegético, GDD §13.4) —
nunca acorde orquestral. LOCKs: geometria da marca de 001–002 intocada.
EXCLUDES: logo gerada/reconstruída por IA, slogan inventado, data/plataforma
não confirmadas no slate (§9).

## 3. Entregáveis (lista fechada)

1. `237_sting_1920x1080.mp4` (2–3 s, com som diegético) e `237_sting_mudo_1920x1080.mp4`.
2. `237_endslate_16x9_1920x1080.mp4` (sting+hold ≥2 s).
3. `237_endslate_9x16_1080x1920.mp4` · 4. `237_endslate_1x1_1080x1080.mp4`.
5. `237_endslate_modo_mono_1920x1080.png` e `237_endslate_modo_reverso_1920x1080.png` (frames finais).
6. `237_projeto-fonte_hyperframes/` (HTML do sting/slates).
7. Linhas de manifesto (síntese §11).

## 4. Especificações técnicas

- Masters 1920×1080@30 / 1080×1920@30 / 1080×1080@30, H.264 ≥8 Mbps +
  AAC-LC 48 kHz quando houver som (YouTube 1080p SDR [EV:
  <https://support.google.com/youtube/answer/1722171?hl=en>]; Steam 5.000+
  Kbps H.264/AAC preferidos [EV:
  <https://partner.steamgames.com/doc/store/trailer>]).
- SVG é **autoria**; o vídeo nasce do PNG/SVG-mestre de 001–002 renderizado
  por composição Hyperframes (runtime de vídeo = HTML→MP4, não playback no Bevy).
- Hold final ≥2 s (proposta de legibilidade); sem flash em sequência —
  limiares WCAG de flash = [NV] (síntese §13.9), respeitar §238.

## 5. Caminho de produção

1. Importar lockups aprovados de 001–002 (nada de redesenhar à mão no vídeo).
2. Compor sting+slates em **Hyperframes (Apache-2.0 [EV], §6)** — 3 tamanhos
   da mesma composição, safe-area central no 9:16/1:1.
3. Som: 1 clique diegético licenciado (§6) ou mudo; mix medido (§8).
4. Encode local **FFmpeg/LGPL [EV]** (§6); distribuir como trecho reutilizável
   para 229/230/231/232 (não regravar por vídeo).

## 6. Licença e proveniência (ação obrigatória)

- Marca 001–002: original com cessão FOSS ou CC0/BY conforme §0.4 da síntese;
  este ID só consome o arquivo aprovado (hash no manifesto).
- Hyperframes **Apache-2.0 [EV]** <https://github.com/heygen-com/hyperframes/blob/main/LICENSE>;
  FAQ: render local livre, mídia adicionada mantém licença [EV:
  <https://hyperframes.heygen.com/faq>].
- FFmpeg **LGPL local [EV]** <https://ffmpeg.org/legal.html>.
- Remotion só contraste [EV: <https://www.remotion.dev/license>]; **IA fora
  dos canônicos [NV jurídico]** — sting reconstruído por IA violaria os locks
  da marca.

## 7. Acessibilidade e localização

- Nome em texto nítido ≥4,5:1 (GDD §12.4), legível em miniatura e em escala 200%.
- Versão muda completa (sting visual basta); som nunca é a única assinatura.
- Sem texto corrido no slate (só logo+nome) — localização = trocar lockup de 001–002.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Geometria confere pixel a pixel com o lockup de 001–002 (sobreposição).
- [ ] Hold final ≥2 s parado e legível nos 3 formatos; safe-area 9:16 conferida.
- [ ] Sem flash sequencial; transição ≤300 ms (§238) ou corte seco.
- [ ] Probe encode por arquivo; versão muda existe para 16:9.

## 9. Riscos, alternativas e pendências [NV]

- **Bloqueador:** marca 001–002 ainda não travada — sem ela, este ID não sai
  do greybox (usar símbolo provisório rotulado "não final" no manifesto).
- Plataformas/data no slate = [NV] até decisão de loja (240–254); slate nasce
  sem esses campos, acréscimo futuro é nova versão, não edição silenciosa.

---
