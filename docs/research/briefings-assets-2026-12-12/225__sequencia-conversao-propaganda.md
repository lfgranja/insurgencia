# 225 — Sequência de conversão por propaganda (Insurgência, 2026-12-12)

> Premissa (220–239): Bevy 0.20.1 **sem playback de vídeo** **[EV]**
> https://docs.rs/bevy/0.20.1/bevy/ · https://docs.rs/crate/bevy/0.20.1/features .
> Sequências = câmeras in-engine por evento, **um sistema só**, puláveis,
> reduzir-movimento; externo de captura (220). `bevy_cutscene 0.1.0` ∝ `^0.19`
> **[EV]** https://crates.io/api/v1/crates/bevy_cutscene/0.1.0/dependencies — 0.20.1 **[NV]**.
> GDD §5.4 (narrativa ambiental, sem cutscene longa) e §13.5 (grupo ≥2, sem
> heroificação); recompensa sonora = silêncio (síntese §§5.1/6, GDD §13.4).

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 225__sequencia-conversao-propaganda |
| Asset (pt-BR) | Sequência de conversão de Súdito por canalização de Propaganda (+ reversão) |
| Categoria | vídeo |
| Onda de criação | bloco 220 |
| Prioridade | P0 |
| Depende de (IDs) | 221, VFX propaganda 055–066 (folhas-mesh), Súdito propagandista 070–079, cartazes 178–189 |
| Bloqueia (IDs) | 220 (clipe de conversão), trailer 229+ |
| Impacto no jogador | legibilidade de gameplay (conversão acontece ou não) + imersão |
| Esforço estimado | M — 2 trilhas curtas sobre molde 223; VFX/clipes já briefados |
| Estado no repo hoje | ausente — conversão só textual; súditos sem visual (síntese §0.2) |

## 1. Objetivo e papel no jogo

Mostrar a tese do jogo num gesto: papéis distribuídos → o Súdito **para de
atacar**, recebe/distribui papel, troca a faixa (síntese §4). Reversão (dano
reverte em 90t) mostra o inverso com a mesma gramática.

- **Gatilho (evento/comando):** canalização `propaganda` concluída no espelho
  (conversão 120t = 4 s a 30 Hz; reversão 90t = 3 s — AGENTS/síntese §4) **[NV
  nome do evento; constantes de `origin/dev`, síntese §0.1]**.
- **Plano(s):** A (0–2 s) plano médio do grupo ≥2: canalizador + Súdito-alvo,
  folhas-mesh A4 em flutter; B (2–4 s) o Súdito abaixa a arma, pega papel,
  faixa troca de cor **e de forma** (ent., não só cor); C (4–5 s) segura 1 s de
  silêncio visual (vozes de combate somem — mix, não arquivo, síntese §6).
  Reversão: mesmo plano, faixa volta e o ataque retoma no fim.
- **Duração-alvo:** conversão **4–6 s**; reversão **3–4 s** (câmera não estica a sim).
- **Captions de evento do log:** `[propaganda — canalizando]`,
  `[conversão — súdito parou de atacar]`, `[a multidão silencia por 2 s]`,
  `[reversão — súdito retomou o ataque]` (modelo síntese §5.2).
- **Fallback:** reduzir-movimento = plano fixo único + captions; pular = estado
  final já aplicado. Ausente: conversão só no HUD (perde o gesto-assinatura).

## 2. Direção (visual/sonora/de conteúdo)

Papel é o efeito: 30–60 folhas-mesh c/ texto borrado original, pousam no chão
(síntese §4), nunca legível como cartaz-texto no plano. **LOCKS:** grupo ≥2,
faixa por forma+cor, silêncio como recompensa. **EXCLUDES:** aura/anel de
energia, brilho mágico, líder retratado no centro, texto de IA em mallotes.
Som: papel sacudindo/folheando + ducking de vozes 2 s (não é arquivo).

## 3. Entregáveis (lista fechada)

1. `seq_propaganda_conversao` 4–6 s (+ reduzir-movimento).
2. `seq_propaganda_reversao` 3–4 s (+ reduzir-movimento).
3. Captions-modelo das 4 linhas do §1 (pt-BR, do log).
4. Captura 220 de ambas (horizontal+vertical, sem HUD; 1 versão com HUD p/ QA).

## 4. Especificações técnicas

- Trilha do sistema 221; VFX de folhas e clipes (`leaflet_distribute_loop`,
  `talk_loop`) via 055–066/030–035. Gás/escudo não participam aqui.
- Sem vídeo embarcado **[EV]** https://docs.rs/crate/bevy/0.20.1/features ;
  stills `Screenshot` **[EV]**
  https://docs.rs/bevy_render/0.20.1/bevy_render/view/window/screenshot/struct.Screenshot.html
- Interromper canalização apaga o efeito na hora (anel de giz some, síntese §4);
  a trilha deve cancelar-se no mesmo tick do evento de interrupção **[NV API]**.

## 5. Caminho de produção

1. Greybox: folhas como quads procedurais + faixa trocável por material.
2. Ligar aos eventos conversão/reversão/interrupção do espelho; testar cancelar.
3. Validar troca de faixa por forma (daltonismo) a 1080p/360p.
4. Capturar via 220. Final após Súdito 070–079 e sistema de cartazes 178–189.

## 6. Licença e proveniência (ação obrigatória)

Folhas/cartazes em quadro: texto original ou CC0/CC-BY c/ manifesto §11.1
síntese + snapshot datado; cartaz histórico WPA só moodboard interno, nunca
textura embarcada sem edição (síntese §8.2). SA/NC/ND/QAL-pacote fora (§0.4).

## 7. Acessibilidade e localização

WCAG 2.2 SC 1.2.2 **[EV]** EN https://www.w3.org/TR/WCAG22/#captions-prerecorded ·
PT-BR https://www.w3.org/Translations/WCAG22-pt-BR/ · FR
https://www.w3.org/Translations/WCAG22-fr/ (ducking/silêncio também se legenda:
`[a multidão silencia por 2 s]`). Conversão nunca só por cor da faixa (forma +
pose + caption). Sem tutorial >3 linhas (§12.5) — sequência confirma, não ensina.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Conversão 4–6 s / reversão 3–4 s; interrupção cancela trilha no mesmo tick.
- [ ] Troca de estado legível sem áudio, sem daltonismo, a 360p.
- [ ] Captions = log 1:1, incl. `[a multidão silencia por 2 s]`.
- [ ] Nenhum texto legível gerado por IA nos papéis em quadro.
- [ ] Captura 220 arquivada; hash da sim inalterado pela apresentação **[NV até 221]**.

## 9. Riscos, alternativas e pendências [NV]

- Folhas-mesh caras em mobile/fracos → reduzir N por orçamento (síntese §4 é
  proposta de arte **[NV medição]**); fallback quads estáticos pousados.
- Eventos de conversão/reversão no espelho **[NV]**; constantes **[NV reconciliar]**.
