# 221 — Loop de título + vinheta de abertura (Insurgência, 2026-12-12)

> Premissa (220–239): Bevy 0.20.1 **sem playback de vídeo** **[EV]**
> https://docs.rs/bevy/0.20.1/bevy/ · https://docs.rs/crate/bevy/0.20.1/features
> (feature `mp4` = áudio AAC). Sequências = câmeras/trilhas in-engine por evento
> da sim, **um sistema só**, puláveis, modo reduzir-movimento; externo deriva de
> captura (220). `bevy_cutscene 0.1.0` exige `bevy ^0.19` **[EV]**
> https://crates.io/api/v1/crates/bevy_cutscene/0.1.0/dependencies — alvo 0.20.1 **[NV]**.
> GDD §5.4: narrativa ambiental, sem cutscene longa/diálogo longo; §12.5: nenhum
> tutorial em vídeo/texto >3 linhas nos primeiros 2 min — vinheta **não** é tutorial.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 221__loop-titulo-vinheta-abertura |
| Asset (pt-BR) | Loop de tela-título ao vivo (Ilha Central) + vinheta de abertura pulável |
| Categoria | vídeo |
| Onda de criação | bloco 220 |
| Prioridade | P1 (loop P0 quando a tela-título 207–218 existir) |
| Depende de (IDs) | 220 (captura p/ trailer), tela-título 207–218, Ilha Central 080–095 |
| Bloqueia (IDs) | — (material público deriva via 220/229+) |
| Impacto no jogador | identidade/imersão na primeira tela; acessibilidade (pular/reduzir) |
| Esforço estimado | M — 1 trilha de câmera + gate de sistema único; arte vem de 080–095 |
| Estado no repo hoje | ausente — sem tela-título; cliente sobe direto no mundo procedural |

## 1. Objetivo e papel no jogo

Porta de entrada: o jogador lê *Insurgência = chegar à Ilha Central e estabelecer
autogestão* só pelas imagens do arquipélago (GDD §5.4), sem texto explicativo.

- **Gatilho:** loop — estado `TelaTitulo` do cliente (proposto) entra → câmera
  lenta dispara. Vinheta — **primeira** confirmação de “Nova partida”/boot
  (flag local, pulável desde o frame 1); repetição não força.
- **Plano(s) (vinheta 8–15 s, síntese §9):** A (0–5 s) plano geral alto do
  arquipélago, push-in lento; B (5–11 s) arco baixo revelando os 3 Nós da Ilha
  Central (produção/comunicação/segurança); C (11–15 s) assenta na zona segura
  do título. Loop: volta a A sem corte seco (dissolve ≤300 ms, motion de UI §9).
- **Duração-alvo:** vinheta **8–15 s**; loop contínuo até input (sem timeout).
- **Captions de evento do log:** nenhum evento de sim no título → legenda única
  opcional `[ambiente — vento e água]` só se houver stem de áudio audível;
  nunca narração. Log arquivado = linha `titulo_loop_iniciado` (proposta).
- **Fallback:** modo reduzir-movimento ou pular = plano fixo da Ilha Central +
  logo/UI estáticos; sem câmera, sem vinheta. Se ausente: tela-título sobre
  fundo chapado — perde identidade, não perde função (tela 207–218 cobre).

## 2. Direção (visual/sonora/de conteúdo)

Paleta neutra de gesso da Ilha Central c/ cor da equipe só no último estado
(GDD §13.3 [HIPÓTESE]); silhueta das 3 ilhas+pontes→centro (marca, síntese §8.4).
**LOCKS:** Ilha Central intacta (vitória não destrói — GDD §6.2), grupo ≥2 se
houver figuras, sem herói isolado na luz (GDD §13.5). **EXCLUDES:** texto no
plano (nome/título é UI), magia/aura, trilha orquestral épica (GDD §13.4),
marca real, Paragon (§13.1). Áudio: só ambiente diegético (ilha), sem sting.

## 3. Entregáveis (lista fechada)

1. Trilha `seq_titulo_loop` (loop infinito: push-in+arco+retorno, zona segura 16:9/4:3).
2. Trilha `seq_abertura_vinheta` 8–15 s (planos A→B→C acima), pulável.
3. Variante reduzir-movimento das duas (cortes fixos, 0 deslocamento de câmera).
4. Linha de log/caption `[ambiente — vento e água]` (só se stem audível).
5. Captura 220: `titulo_loop` 15 s limpos 1080p+vertical (p/ teaser vinheta 230+).

## 4. Especificações técnicas

- Só câmera `Transform` keyframe do sistema único de apresentação (cliente);
  nunca entra no `Mundo`/hash determinístico (**[NV]** nomes de estado até o
  sistema existir). Controllers first-party são feature-gated/off-default **[EV]**
  https://docs.rs/bevy_camera_controller/0.20.1/bevy_camera_controller/.
- Sem arquivo de vídeo no cliente **[EV]** https://docs.rs/crate/bevy/0.20.1/features
  (176 features, 75 default; nenhum loader de vídeo) — loop é cena viva.
- Still derivada: `Screenshot::primary_window()` assíncrono c/ observer **[EV]**
  https://docs.rs/bevy_render/0.20.1/bevy_render/view/window/screenshot/struct.Screenshot.html
- Transições de UI ≤300 ms e pulso/foco conforme motion de UI (síntese §9).
- Custo em runtime alvo: 0 MB de asset novo (reusa cena 080–095).

## 5. Caminho de produção

1. Marcar âncoras de câmera da Ilha Central (A/B/C) sobre greybox/final 087–094.
2. Escrever trilhas no sistema único (221 é o primeiro consumidor → fixa a API).
3. Ligar gatilhos de estado + pular (Esc/Enter/botão “Pular”) + reduzir-movimento.
4. Capturar via 220 (loop+vinheta) e revisar em resolução nativa.
Greybox: cubos do cliente atual bastam p/ validar timing; final após ILHA Central.

## 6. Licença e proveniência (ação obrigatória)

Trilhas/câmera = código+autoria do projeto (sem asset terceiro). Cena em quadro
segue §6 do 220: snapshot datado + campos do manifesto síntese §11.1 por asset
visível; CC BY-SA/-NC/-ND e QAL-pacote fora (síntese §0.4). Nada a creditar em
tela além dos créditos gerais (OFL/CC-BY/ISC, síntese §7.3 telas).

## 7. Acessibilidade e localização

WCAG 2.2 SC 1.2.2: legendas p/ áudio pré-gravado em mídia sincronizada **[EV]** EN
https://www.w3.org/WAI/WCAG22/#captions-prerecorded (+Understanding
https://www.w3.org/WAI/WCAG22/Understanding/captions-prerecorded.html) · PT-BR
https://www.w3.org/Translations/WCAG22-pt-BR/ · FR https://www.w3.org/Translations/WCAG22-fr/ .
Aqui o “áudio” é ambiente ao vivo: legenda de evento `[ambiente — …]` equivalente
no log; em captura externa (220) vira `.vtt` pt-BR. Reduzir-movimento = configuração
do cliente (cortes fixos); pular sempre visível/focável; contraste do título ≥4,5:1
(GDD §12.4). Sem texto >3 linhas (GDD §12.5) — título é UI, não tutorial.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Loop roda ≥60 s sem repetir corte seco nem travar; zona segura respeitada.
- [ ] Vinheta mede 8–15 s, pulável em ≤1 input, e não re-executa após 1ª vez.
- [ ] Reduzir-movimento: deslocamento de câmera = 0 nos dois modos.
- [ ] Nenhum texto de tutorial >3 linhas; nenhum nome de ilha gravado no plano.
- [ ] `hash_estado()` inalterado com/sem trilha (apresentação fora da sim) **[NV até o sistema existir]**.
- [ ] Captura 220 de loop+vinheta arquivada c/ `.vtt` do log.

## 9. Riscos, alternativas e pendências [NV]

- Ilha Central final (087–094) atrasar → vinheta sobre greybox, re-capturar depois.
- API de estados do cliente p/ gatilho **[NV]** — fixar no sistema único (221).
- Sim divergente no checkout (síntese §0.1) não bloqueia: título não lê constante
  de sim, só a cena do cliente.
