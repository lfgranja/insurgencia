# 238__motion-ui-tokens — Tokens de motion de UI

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 238__motion-ui-tokens |
| Asset (pt-BR) | Tokens de movimento (duração/easing/distância) para UI do jogo e overlays de vídeo |
| Categoria | ui |
| Onda de criação | bloco 229–239 (entregáveis externos de vídeo) |
| Prioridade | P0 |
| Depende de (IDs) | 010–024 (tokens de UI/HUD P0); 220–228 (sequências puláveis) |
| Bloqueia (IDs) | 229–237 (overlays), telas 207–218 |
| Impacto no jogador | acessibilidade (reduzir movimento) + legibilidade (feedback temporal) |
| Esforço estimado | S — tabela JSON + spec; implementação consome os tokens |
| Estado no repo hoje | parcial procedural — HUD em texto com polling por frame, sem tokens (§§0.2/7 da síntese) |

## 1. Objetivo e papel no jogo

Um vocabulário único de tempos para HUD, telas e overlays de vídeo: quanto
demora cada transição, qual easing, quanto um elemento se move, e o que muda
no modo "reduzir movimento". Liga com o feedback de canalização interrompida
(some em 0,8 s — GDD §12.3), pulso de minimapa (síntese §9: forma+escala) e
sequências puláveis com modo reduzir-movimento (síntese §9). Sem tokens, cada
tela inventa um tempo e o modo acessível vira remendo.

## 2. Direção (visual/sonora/de conteúdo)

Material e direto: elementos aparecem por presença (fade/opacidade) mais que
por voo; deslocamentos curtos (≤8 px lógicos); pulso só por escala+forma,
nunca piscar em frequência alta. Easing nomeado por intenção (`ease-out` p/
entrada, `ease-in` p/ saída, linear p/ progresso cônico). LOCKs: nenhuma
transição >300 ms para chrome de UI (síntese §9 [EV local]); foco de botão
visível **sem depender de movimento** (síntese §7/WCAG). EXCLUDES: parallax
decorativo em HUD, bounce elástico em alertas, flash sequencial.

## 3. Entregáveis (lista fechada)

1. `238_motion-tokens.json` — tokens nomeados (duração ms, easing, distância, escala).
2. `238_motion-ui-spec.md` — tabela token → uso (HUD, telas, overlays §229–237) + modo reduzido.
3. `238_motion_preview.html` (prova visual dos tokens em página estática, fora do pacote).
4. Linhas de manifesto (síntese §11) dos 3 itens + registro de versão dos tokens.

## 4. Especificações técnicas

- **Teto de duração [EV local — síntese §9]:** transições de UI ≤300 ms;
  exceções nomeadas só as já canônicas (barra de canalização some em 0,8 s,
  GDD §12.3; pulso de autogestão é evento de mundo, não chrome).
- **Puláveis/reduzido:** sequências 220–228 puláveis e com modo reduzir
  movimento (síntese §9); no modo reduzido, durações viram opacidade/corte ≤120 ms e pulso vira troca de forma estática.
- **Implementação:** Bevy consome os valores como constantes de UI (sem
  playback de vídeo); overlays Hyperframes usam os **mesmos** nomes/valores
  (composição HTML com timeline pausada — repositório [EV §6]).
- Escala 200% via `RemSize` (síntese §7) não altera durações — movimento não
  escala com fonte.

## 5. Caminho de produção

1. Extrair usos reais de 010–024 (HUD/telas) e 229–237 (overlays) → lista fechada de tokens.
2. Escrever `238_motion-tokens.json` (nomes pt-BR estáveis, valores em ms/px lógicos).
3. Página de prévia provando cada token (incl. modo reduzido lado a lado).
4. Revisão de acessibilidade (§7) → versionar tokens; telas consomem por nome, nunca por número solto.

## 6. Licença e proveniência (ação obrigatória)

- Conteúdo original do projeto (tabela/JSON) — declaração no manifesto (síntese
  §11), sem dependência de terceiros.
- Prévia em HTML pode usar **Hyperframes Apache-2.0 [EV]** para prototipar
  overlays <https://github.com/heygen-com/hyperframes/blob/main/LICENSE>; a
  página de prévia é ferramenta de autoria, não asset embarcado.
- FFmpeg/LGPL **não** se aplica (nenhum encode neste ID) [EV:
  <https://ffmpeg.org/legal.html>]; Remotion/IA de vídeo fora [EV/NV:
  <https://www.remotion.dev/license>].

## 7. Acessibilidade e localização

- Modo reduzir-movimento é token, não toggle visual: mesmas informações,
  sem deslocamento/pulso. Desligar áudio/movimento nunca remove informação
  (GDD §12.4).
- Foco visível por contorno+forma, não por animação/escala (§7 da síntese).
- Limiares WCAG de flash = **[NV]** (síntese §13.9) — enquanto [NV], proibir
  piscar >2/s em qualquer token.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Todo token ≤300 ms (exceto exceções nomeadas do §4); nenhum número solto fora do JSON nas telas amostradas.
- [ ] Modo reduzido provado na prévia: zero deslocamento, informação idêntica.
- [ ] Pulso do minimapa legível por forma+escala em daltonismo (teste com filtro).
- [ ] Versionamento: mudança de token exige bump + registro no manifesto.

## 9. Riscos, alternativas e pendências [NV]

- Easing exato por widget (shader de recarga cônica [NV], síntese §13.8) não
  bloqueia os tokens de chrome; deixar como pendência nomeada no JSON.
- Se 010–024 atrasar, este ID trava com ele — tokens nascem da lista de usos,
  não de gosto isolado.

---
