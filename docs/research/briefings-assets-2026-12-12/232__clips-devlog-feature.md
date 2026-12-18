# 232__clips-devlog-feature — Clips de devlog por sistema (feature clips)

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 232__clips-devlog-feature |
| Asset (pt-BR) | Clips curtos de devlog YYYY-MM · um por sistema, com lower-thirds e legendas |
| Categoria | vídeo |
| Onda de criação | bloco 229–239 (entregáveis externos de vídeo) |
| Prioridade | P1 |
| Depende de (IDs) | 220–228 (sequências), biblioteca-mestra de capturas (síntese §9); áudio/legendas 140–157 |
| Bloqueia (IDs) | 239 |
| Impacto no jogador | identidade (transparência de desenvolvimento) + legibilidade de sistemas |
| Esforço estimado | M — template único reutilizável; custo por clip é baixo após o molde |
| Estado no repo hoje | ausente — categoria vídeo vazia (§0.2 da síntese) |

## 1. Objetivo e papel no jogo

Mostrar **um** sistema funcionando por clip (coleta, propaganda, sincronia,
alavancas, construção, greve), com narração/legenda curta dizendo a regra —
não o jogo inteiro. É o formato de devlog da síntese §9 ("clips de devlog
(rolantes)"). Ligação direta com o GDD §12.5: o clip externo **não** substitui
a dica no jogo (ícone F a ≤2 m em ≤1 s, máx. 3 linhas nos 2 primeiros
minutos); ele aprofunda fora da partida para quem já jogou ou vai testar.
Se ausente, devlog vira texto sem prova visual do sistema.

## 2. Direção (visual/sonora/de conteúdo)

Molde único Hyperframes: título do sistema (1 card, ≤6 palavras) → gameplay
limpo com HUD → 1 card de regra ("3 aliados · janela de 5 s") → assinatura
"Insurgência — protótipo" quando a captura for de build sem rede.
Narração pt-BR **gravada** (voz humana) ou só legendas descritivas; **sem
avatar de IA como apresentador canônico** (§6). Som diegético do sistema em
primeiro plano; silêncio da Propaganda preservado e legendado.
LOCKS: grupo ≥2 nas tomadas coletivas; cor nunca sozinha (número/forma).
EXCLUDES: promessa de feature não implementada; gameplay de IA; locução
estrangeira "neutra" (síntese §5.1: murmúrio/alto-falante em pt-BR).

## 3. Entregáveis (lista fechada)

Por clip de sistema (6 sistemas × 4 arquivos = 24):
`232_<sistema>_1920x1080.mp4`, `232_<sistema>_legenda_pt-BR.vtt`,
`232_<sistema>_poster_1920x1080.png` (frame limpo), linha de manifesto.
Sistemas: 1 `coleta` · 2 `propaganda` · 3 `sincronia` · 4 `alavancas` ·
5 `construcao` · 6 `greve`.
Mais: 7. `232_devlog_template_hyperframes/` (projeto-fonte HTML do molde);
8. `232_devlog_episodio-modelo_1920x1080.mp4` (compilação de 3 clips + abertura).

## 4. Especificações técnicas

- 1920×1080, 30 fps progressivo, H.264 High Profile ≥8 Mbps + AAC-LC 48 kHz
  estéreo (YouTube 1080p SDR = 8 Mbps a 24/25/30 fps, áudio 48 kHz [EV:
  <https://support.google.com/youtube/answer/1722171?hl=en>]; pt-BR/fr com
  `?hl=pt-BR`/`?hl=fr`). Duração-alvo por clip: 20–45 s (proposta de arte —
  teto de Shorts não se aplica a vídeo comum; manter ≤60 s quando o mesmo
  arquivo for reaproveitado como Short ≤1 min, cf. bloqueio >1 min com claim
  [EV: <https://support.google.com/youtube/answer/15424877?hl=en>]).
- Shorts: arquivo vertical/quadrado ≤3 min vira Short [EV:
  <https://support.google.com/youtube/answer/12779649?hl=en>] — variante
  vertical, se pedida, segue o §230 (não duplicar aqui).
- Loudness: medir com `loudnorm`/`ebur128` (síntese §11.2, true-peak ≤
  −1 dBTP); alvo de plataforma = [NV] (§9 do §229).

## 5. Caminho de produção

1. Capturar cada sistema na biblioteca-mestra/sequências 220–228 (sem IA).
2. Montar no **molde Hyperframes (Apache-2.0 [EV]**, §6): título → gameplay →
   card de regra; lower-third com nome do sistema e build.
3. Gravar narração pt-BR (ou gerar só legendas); mix diegético sob a voz.
4. Exportar `.vtt` pt-BR closed a partir do roteiro; tracks de som não-fala
   entre colchetes (síntese §5.2).
5. Encode local **FFmpeg/LGPL [EV]** (§6); QC §8; publicar em YouTube/site com
   `.vtt` (não só queimado — ver §7).

## 6. Licença e proveniência (ação obrigatória)

- Hyperframes **Apache-2.0 [EV]** <https://github.com/heygen-com/hyperframes/blob/main/LICENSE>;
  FAQ: render local grátis/sem conta, mídia adicionada mantém licença própria
  [EV: <https://hyperframes.heygen.com/faq>]. Vozes hospedadas HeyGen são
  serviço pago separado — **não usar**; gravar local [EV, mesma FAQ].
- FFmpeg **LGPL local [EV]** <https://ffmpeg.org/legal.html>.
- Remotion só contraste [EV: <https://www.remotion.dev/license>].
- **IA de vídeo/avatar de IA: fora dos canônicos [NV jurídico]** — termos
  divergentes não verificados; avatar falando pelo projeto criaria prova falsa
  de "apresentador oficial" sem cessão.
- Voz humana: cessão escrita para FOSS/forks (síntese §0.4) arquivada com a
  linha de manifesto; SFX só CC0/CC-BY com snapshot (síntese §5).

## 7. Acessibilidade e localização

- Closed `.vtt` pt-BR (YouTube/site) é o padrão deste ID — descritivo, com
  sons ("[alavanca — 2 de 3]", "[a multidão silencia por 2 s]") — WCAG 2.2
  SC 1.2.2 [EV: <https://www.w3.org/TR/WCAG22/#captions-prerecorded>].
- Open captions queimadas só na variante que for para Steam/feed (§230/§229).
- Transcrição completa do episódio-modelo publicada junto (texto acessível).
- Sem informação só por cor; contador de sincronia sempre com número.

## 8. QA — critérios de aceitação (checáveis)

- [ ] 6 clips × (mp4 + vtt + poster) + molde-fonte arquivados e manifestados.
- [ ] Cada clip: 1 sistema só; card de regra confere com o GDD (ex.: janela
      5 s/3 aliados na sincronia; erro de alavanca reinicia só a ilha — §12.5).
- [ ] Nenhuma captura rotulada "5v5 ao vivo" sem rede real (§2).
- [ ] `.vtt` sincronizado em amostra de 10 s por clip; poster sem texto.
- [ ] Probe de encode + relatório de loudness por arquivo.

## 9. Riscos, alternativas e pendências [NV]

- Captura determinística headless [NV] (síntese §13.3) — fallback janela.
- Voz/narração dependem de cessão (§6); sem cessão, publicar versão só com
  legendas descritivas (formato continua válido).
- Duração ideal de devlog rolante é editorial [NV] — 20–45 s é proposta,
  rever com retenção real após 3 episódios.

---
