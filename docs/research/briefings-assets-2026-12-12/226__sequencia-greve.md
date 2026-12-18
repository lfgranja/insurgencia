# 226 — Sequência da greve / parada da máquina (Insurgência, 2026-12-12)

> Premissa (220–239): Bevy 0.20.1 **sem playback de vídeo** **[EV]**
> https://docs.rs/bevy/0.20.1/bevy/ · https://docs.rs/crate/bevy/0.20.1/features .
> Sequências = câmeras in-engine por evento, **um sistema só**, puláveis,
> reduzir-movimento; externo de captura (220). `bevy_cutscene 0.1.0` ∝ `^0.19`
> **[EV]** https://crates.io/api/v1/crates/bevy_cutscene/0.1.0/dependencies — 0.20.1 **[NV]**.
> GDD §§5.4/13.5: Industrial = tensão coletiva; o gesto (sabotar/negociar/
> ocupar) é a iconicidade, sem heroísmo isolado. Sem cutscene longa (§5.4).

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 226__sequencia-greve |
| Asset (pt-BR) | Sequência da Greve: máquina operando → sabotada → parada (silêncio) |
| Categoria | vídeo |
| Onda de criação | bloco 220 |
| Prioridade | P0 |
| Depende de (IDs) | 221, máquina da Greve 100–110/055–066 (correia/vapor/faíscas), trabalhadores de negociação 070–079 |
| Bloqueia (IDs) | 220 (clipe de greve), trailer 229+ |
| Impacto no jogador | legibilidade de gameplay (linha de produção parou) + imersão |
| Esforço estimado | M — 1 trilha com 3 estados de máquina; reusa molde 223 |
| Estado no repo hoje | ausente — máquinas/sabotagem só existem como regra/HUD-texto |

## 1. Objetivo e papel no jogo

A greve é a parada coletiva do meio de produção (GDD §6.2: tríade
Artesão–Guerreiro–Intelectual espelha os 3 Nós): o jogador vê a esteira parar,
o vapor cessar e o chão de fábrica silenciar — recompensa é o silêncio
(síntese §§5.1/6), não um *sting*.

- **Gatilho (evento/comando):** sabotagem concluída no espelho — tarefa de
  8 s ou R do Artesão de 4 s (síntese §3.2) **[NV nome do evento; constantes de
  `origin/dev`, síntese §0.1]**. Reinício/reparação dispara a trilha inversa curta.
- **Plano(s):** A (0–2,5 s) geral do galpão: esteira/correia em movimento,
  grupo ≥3 trabalhando (sem close de herói); B (2,5–5 s) detalhe do vetor —
  faíscas balísticas com queda+esfriamento, correia frouxa, vapor cortado;
  C (5–7 s) plano aberto já parado: óleo, correia imóvel, luz de trabalho —
  1 s de silêncio segurado antes de devolver o controle.
- **Duração-alvo:** **6–8 s** (parada) / **3 s** (reinício, só A→C ao contrário).
- **Captions de evento do log:** `[máquina — operando]`,
  `[sabotagem — correia parada]`, `[máquinas param]`,
  `[greve — linha de produção parada]` (modelo síntese §§5.1–5.2).
- **Fallback:** reduzir-movimento = plano B fixo + captions; pular = máquina já
  no estado final da sim. Ausente: parada só por áudio/HUD (perde o gesto).

## 2. Direção (visual/sonora/de conteúdo)

Ferrugem/grafite/amarelo de segurança (§13.3 GDD [HIPÓTESE]); brilho só físico
(faísca de metal quente, lâmpada) — nada de aura/anel (síntese §4 Pilar II).
**LOCKS:** 3 estados da máquina legíveis por movimento (correia/vapor/vibração).
**EXCLUDES:** explosão cinematográfica, incêndio espetacular, orquestra,
caricatura do trabalhador, marca real de fábrica. Som: ganho do loop → 0 (§5.1).

## 3. Entregáveis (lista fechada)

1. `seq_greve_parada` 6–8 s (A→B→C) + variante reduzir-movimento.
2. `seq_greve_reinicio` 3 s (trilha inversa) + variante reduzir-movimento.
3. Captions-modelo das 4 linhas do §1 (pt-BR, do log).
4. Captura 220 de ambas (horizontal+vertical; versão com HUD só p/ QA).

## 4. Especificações técnicas

- Trilha do sistema 221; estados visuais da máquina (correia animada, vapor,
  faíscas+fumaça+óleo) via props 100–110 + VFX 055–066. Câmera lê estado do
  espelho, nunca força transição de gameplay.
- Sem vídeo embarcado **[EV]** https://docs.rs/crate/bevy/0.20.1/features ;
  stills `Screenshot` **[EV]**
  https://docs.rs/bevy_render/0.20.1/bevy_render/view/window/screenshot/struct.Screenshot.html
- Tempos de sabotagem (8 s tarefa / 4 s R) são de `origin/dev` (síntese §3.2)
  **[NV reconciliar]** e **não** são a duração da trilha (6–8 s de câmera).

## 5. Caminho de produção

1. Greybox: correia = textura/UV rolando ou mesh deslocando; faísca = pontos CPU.
2. Ligar gatilhos parada/reinício; testar pular durante a queda do vapor.
3. Revisar os 3 estados em stills lado a lado (operando/sabotando/parada).
4. Capturar via 220. Final após máquina hero de 100–110.

## 6. Licença e proveniência (ação obrigatória)

Câmera/trilha próprias; máquina/texturas em quadro seguem 220 §6 (manifesto
síntese §11.1 + snapshot datado; SA/NC/ND/QAL-pacote fora, §0.4).
Sons de fábrica CC0/CC-BY entram por 140–157, não por este briefing.

## 7. Acessibilidade e localização

WCAG 2.2 SC 1.2.2 **[EV]** EN https://www.w3.org/TR/WCAG22/#captions-prerecorded ·
PT-BR https://www.w3.org/Translations/WCAG22-pt-BR/ · FR
https://www.w3.org/Translations/WCAG22-fr/ (`[máquinas param]` legenda o silêncio,
não só o ruído). Estado da máquina por movimento+forma, nunca só por som/cor;
áudio desligado mantém a leitura (GDD §12.4). Sem texto >3 linhas (§12.5).

## 8. QA — critérios de aceitação (checáveis)

- [ ] Parada 6–8 s e reinício 3 s medidos; pular não reverte o estado da máquina.
- [ ] 3 estados distinguíveis em stills, sem áudio e a 360p.
- [ ] Captions conferem com log (incl. `[máquinas param]` no tick da parada).
- [ ] Nenhum efeito fantástico/explosão; faíscas com queda+esfriamento visíveis.
- [ ] Captura 220 arquivada; apresentação fora do hash **[NV até 221]**.

## 9. Riscos, alternativas e pendências [NV]

- Máquina final/vapor atrasarem → greybox de correia marcado no manifesto.
- Sincronia áudio↔planos em captura 220 (mix offline) **[NV]** até o spike 003–007.
- Evento de greve no espelho **[NV nome]**; constantes **[NV reconciliar]**.
