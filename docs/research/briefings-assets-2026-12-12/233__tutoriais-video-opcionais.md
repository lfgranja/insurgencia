# 233__tutoriais-video-opcionais — Tutoriais em vídeo opcionais (externos)

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 233__tutoriais-video-opcionais |
| Asset (pt-BR) | 5 tutoriais externos opcionais, capitulados e legendados (fora do jogo) |
| Categoria | vídeo |
| Onda de criação | bloco 229–239 (entregáveis externos de vídeo) |
| Prioridade | P2 |
| Depende de (IDs) | 220–228 (capturas limpas), 232 (molde/cards), legendas 140–157 |
| Bloqueia (IDs) | — (material de apoio; site/docs em 240–254 pode linkar) |
| Impacto no jogador | acessibilidade (aprender sem reler regras) — sem tocar o onboarding |
| Esforço estimado | M — roteiro didático curto ×5; reuso do molde §232 |
| Estado no repo hoje | ausente — categoria vídeo vazia (§0.2 da síntese) |

## 1. Objetivo e papel no jogo

Aprofundar **fora** da partida o que o GDD §12.5 manda ensinar **dentro** dela
aprendendo fazendo: alavanca → sincronia → painel de recursos, sem tutorial
longo nos 2 primeiros minutos (máx. 3 linhas; dica F a ≤2 m em ≤1 s; erro
reinicia só a sequência da ilha). Os 5 vídeos são **opcionais e linkados**
(site/YouTube), nunca tela de bloqueio in-game nem pré-requisito. Se ausentes,
o jogador aprende só pela dica contextual — aceitável no MVP (GDD §12.5), mas
grupos novos perdem referência para estudar fora da partida.

## 2. Direção (visual/sonora/de conteúdo)

Didático e seco: gameplay pausável por capítulo, cursor/tecla nomeados em
card, regra dita **uma vez** e demonstrada uma vez (mostrar → fazer no mesmo
clip). Ritmo: mostrar sem legenda longa, depois repetir o gesto com narração.
LOCKS: regras idênticas ao GDD/síntese (janela 5 s/3 aliados; ordem de
alavancas por id; erro não reinicia a partida); captura real, sem IA.
EXCLUDES: avatar de IA como professor canônico, promessa competitiva,
tutorial que contradiga a dica contextual do jogo.

**As 5 peças:** 1) mover + interagir (F) · 2) coletar e ler o painel de
recursos · 3) construir barricada/ponte (custo em Materiais) · 4) propaganda e
conversão de Súditos · 5) sincronia e alavancas (erro = reset só da ilha).

## 3. Entregáveis (lista fechada)

Por peça (5 × 4 = 20): `233_tutorial<N>_<slug>_1920x1080.mp4`,
`233_tutorial<N>_<slug>_legenda_pt-BR.vtt`,
`233_tutorial<N>_<slug>_transcricao_pt-BR.md` (texto acessível),
`233_tutorial<N>_<slug>_poster_1920x1080.png` (frame limpo).
Mais: 21. playlist/capítulos (timestamps das 5 peças) em `233_indice-capitulos.md`;
22. linhas de manifesto (síntese §11) de todos os arquivos.

## 4. Especificações técnicas

- 1920×1080@30 progressivo, H.264 ≥8 Mbps + AAC-LC 48 kHz estéreo (YouTube
  1080p SDR 8 Mbps a fps padrão, áudio 48 kHz [EV:
  <https://support.google.com/youtube/answer/1722171?hl=en>; pt-BR `?hl=pt-BR`]).
- Formato **long-form comum do YouTube** (não Shorts): 16:9 padrão em
  computador; o player adapta a outras proporções [EV:
  <https://support.google.com/youtube/answer/6375112?hl=en>] — entregar 16:9
  nativo, sem reframings verticais neste ID.
- Closed captions `.vtt` (não queimadas) — padrão YouTube/site (§7).
  Duração-alvo: 2–4 min/peça (proposta editorial; capítulos permitem pular).

## 5. Caminho de produção

1. Roteiro de 1 página/peça derivado do GDD §12.5 + síntese §§3–5 (regra →
   gesto → erro comum). Revisão de regra antes de gravar.
2. Capturar gesto limpo (220–228) com HUD e dica contextual visíveis —
   prova de que o tutorial **repetе** o jogo, não o substitui.
3. Montar no molde §232 (**Hyperframes Apache-2.0 [EV]**): card da tecla,
   capítulos, narração gravada pt-BR (cessão arquivada) ou só legendas.
4. `transcricao_pt-BR.md` gerada do roteiro + `.vtt` sincronizado.
5. Encode local **FFmpeg/LGPL [EV]** (§6); publicar não listado primeiro,
   linkar de site/docs só após QC.

## 6. Licença e proveniência (ação obrigatória)

- Hyperframes **Apache-2.0 [EV]** <https://github.com/heygen-com/hyperframes/blob/main/LICENSE>;
  FAQ: mídia adicionada mantém licença própria; serviços HeyGen (vozes) são
  pagos/separados — não usar [EV: <https://hyperframes.heygen.com/faq>].
- FFmpeg **LGPL local [EV]** <https://ffmpeg.org/legal.html> (sem embarcar).
- Remotion só contraste [EV: <https://www.remotion.dev/license>].
- **IA de vídeo/avatar: fora dos canônicos [NV jurídico]** — professor de IA
  exigiria termos verificados e cessão de voz/imagem; até lá, voz humana
  cedida ou texto.
- Narração/SFX: cessão escrita FOSS + manifesto (síntese §§0.4/11).

## 7. Acessibilidade e localização

- `.vtt` pt-BR descritivo completo (sons não-fala: "[clique — alavanca 1 de
  3]") — piso WCAG 2.2 SC 1.2.2 [EV]
  <https://www.w3.org/TR/WCAG22/#captions-prerecorded>; transcrição `.md`
  equivalente para quem não assiste.
- Capítulos permitem rever gesto sem reassistir tudo; velocidade natural de
  gameplay (sem aceleração que esconda a janela de 5 s).
- pt-BR master; EN/FR só se houver tradução do roteiro aprovada — fora do escopo P2.

## 8. QA — critérios de aceitação (checáveis)

- [ ] 5 peças com mp4+vtt+transcrição+poster; índice de capítulos publicado.
- [ ] Cada regra conferida contra GDD §12.5/síntese por revisor ≠ autor do roteiro.
- [ ] Nenhum tutorial embutido no jogo excede 3 linhas/2 min (gate do GDD —
      este ID não cria overlay in-game).
- [ ] `.vtt` válido; transcrição bate com a narração (amostra por peça).
- [ ] Probe encode + loudness no manifesto por arquivo.

## 9. Riscos, alternativas e pendências [NV]

- Regras mudam com a reconciliação de constantes (síntese §0.1: GDD × sim) —
  tutorial gravado antes disso pode canonizar número errado; **regravar é
  barato, regra errada é cara**: só gravar após travar constantes.
- Sem cessão de voz: fallback legenda-only (já previsto, §6).
- Retenção de tutorial longo é [NV] editorial — capítulos + transcrição mitigam.

---
