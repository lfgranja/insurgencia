# 222 — Vinhetas de ilha ×12 (Insurgência, 2026-12-12)

> Premissa (220–239): Bevy 0.20.1 **sem playback de vídeo** **[EV]**
> https://docs.rs/bevy/0.20.1/bevy/ · features https://docs.rs/crate/bevy/0.20.1/features
> (`mp4` = áudio AAC). Sequências = câmeras in-engine por evento, **um sistema só**,
> puláveis, reduzir-movimento; externo deriva de captura (220). `bevy_cutscene 0.1.0`
> ∝ `bevy ^0.19` **[EV]** https://crates.io/api/v1/crates/bevy_cutscene/0.1.0/dependencies — 0.20.1 **[NV]**.
> GDD §5.4: identidade ancorada nas ilhas temáticas; cada ilha reconhecível por
> silhueta/cor sem letreiro (§13.2). Síntese §9: vinhetas ×12, template único,
> nome em UI nunca no plano, 4–6 s cada.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 222__vinhetas-ilha-x12 |
| Asset (pt-BR) | Vinheta de apresentação das 12 ilhas (template único instanciado) |
| Categoria | vídeo |
| Onda de criação | bloco 220 |
| Prioridade | P1 |
| Depende de (IDs) | 221 (sistema único), ambiente 080–095, placa-obelisco de estado (040–051) |
| Bloqueia (IDs) | 220 (clipes por ilha), teasers 230+ |
| Impacto no jogador | legibilidade de gameplay (onde estou/o que muda) + identidade por rota |
| Esforço estimado | L — template 1× + 12 instanciações (âncoras/paleta por ilha) |
| Estado no repo hoje | ausente — ilhas do cliente são primitivas procedurais sem vinheta |

## 1. Objetivo e papel no jogo

Apresentar a ilha ao chegar, **sem parar o jogo**: o jogador lê silhueta, paleta e
o objeto-assinatura e volta ao controle reconhecendo o lugar (GDD §5.4).

- **Gatilho (evento proposto):** espelho local emite `ilha_alcancada(ilha_id)`
  na 1ª entrada da partida (ou retorno após travessia de ponte/barca); nunca por
  comando de jogador. Nome exato **[NV]** até o sistema de 221 fixar a API.
- **Plano(s) — template único 4–6 s:** A (0–2 s) geral da ilha por silhueta;
  B (2–4,5 s) detalhe do objeto-assinatura (aqueduto/alavancas, fábrica/greve,
  trapiche/barca, Nós); C (4,5–6 s) retorna ao avatar/controle sem corte brusco.
- **Duração-alvo:** **4–6 s cada** (síntese §9), pulável a qualquer instante.
- **Captions de evento do log:** `[ilha — <nome>]` + caption do stem ambiente da
  rota quando audível (ex. `[ambiente — máquinas em ciclo]`); nome só em UI.
- **Fallback:** reduzir-movimento = 1 plano fixo B de 1,5 s + caption; pular =
  direto ao controle. Se ausente: spawn seco na ilha (legível, sem identidade).

## 2. Direção (visual/sonora/de conteúdo)

Paleta/som por rota **[HIPÓTESE]** GDD §13.3: Superior verde-água/terracota/
cinza-pedra; Central cinza-concreto/ocre e ferrugem/grafite da Industrial;
Inferior verde-pântano/barro/azul raso; Central neutra de gesso.
**LOCKS:** template (3 planos/tempos) idêntico nas 12; mesma altura/luz-base.
**EXCLUDES:** letreiro/nome no mundo, herói isolado, magia, marca real, ruína
sagrada na Ilha Central (tom de decisão, GDD §5.4).

## 3. Entregáveis (lista fechada)

Template `seq_ilha_template` + 12 instanciações (âncoras A/B por ilha, síntese §1):

1. `superior-floresta` (assinatura: aqueduto) · 2. `superior-montanha`
   (alavancas ×3) · 3. `superior-vale` (mirante/cerca-portal)
4. `central-cidade` (praça/painel) · 5. `central-industrial` (fábrica/chaminés)
6. `central-greve` (maquinário/esteira) · 7. `delta-mangue` (raízes-zanca)
8. `delta-foz` (trapiche/canoa) · 9. `delta-barca` · 10. `delta-dique`
11. `delta-confluencia` (postos/rotas) · 12. `ilha-central` (3 Nós)
Cada uma: trilha + variante reduzir-movimento + caption/log + captura 220
(horizontal+vertical 5–6 s úteis).

## 4. Especificações técnicas

- Câmera keyframe própria (sistema de 221); controllers oficiais off-default/
  gated **[EV]** https://docs.rs/bevy_camera_controller/0.20.1/bevy_camera_controller/
  — não depender de `free_camera` p/ apresentação.
- Sem vídeo embarcado **[EV]** https://docs.rs/crate/bevy/0.20.1/features ; stills
  via `Screenshot` assíncrono **[EV]**
  https://docs.rs/bevy_render/0.20.1/bevy_render/view/window/screenshot/struct.Screenshot.html
- 0 MB de asset novo por vinheta (reusa ambiente 080–095); âncora = posição do
  objeto-assinatura no cliente, nunca constante de sim **[NV âncora §0.1 síntese]**.

## 5. Caminho de produção

1. Fechar template em 1 ilha greybox (Floresta) e aprovar timing/zonas seguras.
2. Instanciar âncoras A/B das outras 11 sobre 080–095 (final ou greybox marcado).
3. Ligar gatilho `ilha_alcancada` + pular/reduzir; capturar via 220.
4. Revisão lado a lado das 12 (silhueta legível a 360p, sem ler nome no plano).
Greybox provisório = primitiva do objeto-assinatura; final = prop de 040–051/100–110.

## 6. Licença e proveniência (ação obrigatória)

Trilhas próprias; cena segue 220 §6 (manifesto síntese §11.1 + snapshot datado
por asset CC0/CC-BY visível; SA/NC/ND/QAL-pacote fora, §0.4). Nomes de ilha em
UI = texto do projeto (GDD), sem crédito adicional.

## 7. Acessibilidade e localização

WCAG 2.2 SC 1.2.2 **[EV]** EN https://www.w3.org/TR/WCAG22/#captions-prerecorded ·
PT-BR https://www.w3.org/Translations/WCAG22-pt-BR/ · FR
https://www.w3.org/Translations/WCAG22-fr/ (legendas p/ sons não-fala incluídos).
Reduzir-movimento elimina dolly/arco; estado da ilha nunca só por cor
(placa-obelisco forma+número, síntese §3.6). Caption `[ilha — …]` vem do log,
não do plano — legível sem áudio (GDD §12.4).

## 8. QA — critérios de aceitação (checáveis)

- [ ] 12/12 vinhetas entre 4–6 s, puláveis, template de 3 planos conferido.
- [ ] Cada ilha reconhecível por silhueta+paleta sem ler nome (teste cego interno).
- [ ] Reduzir-movimento: só plano fixo B; pular devolve controle no mesmo tick.
- [ ] Nenhum nome/texto embutido no plano; captions do log por ilha arquivadas.
- [ ] Captura 220 horizontal+vertical das 12 no índice.

## 9. Riscos, alternativas e pendências [NV]

- Ambiente final 080–095 incompleto p/ alguma ilha → vinheta greybox marcada
  `estado: greybox` no manifesto e re-capturada depois (síntese §11.1).
- Gatilho de entrada de ilha pode não existir no espelho **[NV]** → derivar de
  posição do avatar vs. tabela de ilhas do cliente (já há `ilha_em` em lib).
- Contagem de ilhas é **[HIPÓTESE]** do GDD (§6.1: 3+3+5+1) — template aceita N.
