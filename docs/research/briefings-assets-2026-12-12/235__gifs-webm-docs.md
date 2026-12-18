# 235__gifs-webm-docs — GIF/WebM para docs e README

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 235__gifs-webm-docs |
| Asset (pt-BR) | Loops curtos WebM (preferido) + GIF de fallback, com alt-text adjacente |
| Categoria | vídeo |
| Onda de criação | bloco 229–239 (entregáveis externos de vídeo) |
| Prioridade | P0 |
| Depende de (IDs) | 229 (master), 220–228 (capturas), 234 para loops de replay |
| Bloqueia (IDs) | 239; docs/README (240–254) |
| Impacto no jogador | acessibilidade (docs legíveis sem rodar o jogo) + identidade |
| Esforço estimado | S — lote a partir de cenas já capturadas; molde único |
| Estado no repo hoje | ausente — categoria vídeo vazia (§0.2 da síntese) |

## 1. Objetivo e papel no jogo

Provar cada sistema dentro da documentação (README/docs) sem exigir que o
leitor rode o cliente: um loop mudo de 3–6 s por sistema, com frase em alt-text
adjacente dizendo o que acontece (ex.: sincronia 3/3 em 5 s). Cortes de
mecânica, não trailers — o leitor já está no contexto. Se ausente, docs ficam
só em texto e a mecânica material (cerne do GDD) não se vê.

## 2. Direção (visual/sonora/de conteúdo)

Loop limpo, sem áudio (docs não devem tocar som), ritmo de 1 gesto completo:
início neutro → ação reconhecível → retorno visual ao início. Legenda
**queimada curta opcional** só quando o gesto não se lê sozinho (contador
"N/3" já é diegético). LOCKs de §229 (grupo ≥2 em tomadas coletivas).
EXCLUDES: GIF gigante/multimídia de abertura; texto pequeno denso no loop;
cor como única portadora de estado (daltonismo — forma+número, GDD §12.4).

## 3. Entregáveis (lista fechada)

8 sistemas × 4 arquivos (32): `235_<sistema>.loop.webm`, `235_<sistema>.loop.gif`,
`235_<sistema>.poster.png`, `235_<sistema>.alt-text.md` (1 frase pt-BR + link p/ §232/§233).
Sistemas: `coleta`, `propaganda`, `sincronia`, `alavanca`,
`construcao-ponte`, `barricada`, `greve`, `autogestao`.
Mais: linhas de manifesto (síntese §11) com bytes/hash por arquivo.

## 4. Especificações técnicas

- **Teto da síntese §9 [EV local]:** WebM VP9 preferido; GIF ≤30 fps;
  ≤10 MB por arquivo de docs. (Teto de arte — não é exigência de plataforma.)
- WebM: VP9, sem faixa de áudio, loop infinito, ≤6 s, 30 fps, resolução de
  captura 960×540 ou 1280×720 (reduzida de 1080p — proposta para caber no teto).
- GIF: paleta reduzida ≤128 cores, ≤15 fps preferido para peso (≤30 fps é o
  teto), dithering desligado salvo teste visual — parâmetros a validar por
  sistema no encode (§9), nunca afirmar qualidade sem abrir o arquivo.
- Encode: **FFmpeg local [EV]** <https://ffmpeg.org/legal.html> (LGPL;
  VP9 é codec de encode local, nenhum binário embarca).

## 5. Caminho de produção

1. Recortar gestos completos do master §229/capturas 220–228.
2. Ajustar loop-point (frame inicial ≈ final) em **Hyperframes Apache-2.0
   [EV]** p/ overlays se houver, ou direto no encode (§6).
3. Encode duplo WebM VP9 + GIF com FFmpeg local; medir bytes/hash.
4. Poster = frame do meio do loop; alt-text pt-BR de 1 frase por sistema.
5. Inserir em docs **com alt-text adjacente** (nunca só o arquivo); manifesto.

## 6. Licença e proveniência (ação obrigatória)

- FFmpeg **LGPL encode local [EV]** <https://ffmpeg.org/legal.html> — uso como
  ferramenta não transfere licença ao output; sem embarcar binário.
- Hyperframes, quando usado p/ overlay, **Apache-2.0 [EV]**
  <https://github.com/heygen-com/hyperframes/blob/main/LICENSE>.
- Remotion só contraste [EV: <https://www.remotion.dev/license>]; IA de vídeo
  **fora dos canônicos [NV jurídico]**.
- Fonte = capturas próprias (§229/220–228) com linhas de manifesto (síntese
  §11); nenhum loop de terceiros sem snapshot datado da licença.

## 7. Acessibilidade e localização

- Alt-text adjacente obrigatório (síntese §9): descreve ação+regra, não
  "animação de jogo". Poster estático é o equivalente para quem bloqueia mídia.
- Respeitar `prefers-reduced-motion` onde a doc hospedar: oferecer poster +
  botão "reproduzir" em vez de autoplay infinito (prática — validar no tema do site).
- Estado nunca só por cor: contar "1/2/3" e forma visíveis no loop da sincronia.

## 8. QA — critérios de aceitação (checáveis)

- [ ] 8×(webm+gif+poster+alt-text) presentes; cada arquivo ≤10 MB (hash/bytes no manifesto).
- [ ] GIF ≤30 fps; WebM sem áudio; loop sem salto visível (conferir frame inicial/final).
- [ ] Alt-text confere com o gesto (revisor ≠ autor confere 1 frase/sistema).
- [ ] Abrir cada GIF/WebM em escala 100% — sem banding/legibilidade destruída pela paleta.

## 9. Riscos, alternativas e pendências [NV]

- Peso × legibilidade do GIF varia por cena (fumaça/folhas punem paleta) —
  parâmetro por sistema = [NV] até encode-teste; WebM é o master, GIF é fallback.
- Se um gesto não loopar limpo, entregar WebM com pausa final em vez de loop
  forçado (documentar no alt-text).

---
