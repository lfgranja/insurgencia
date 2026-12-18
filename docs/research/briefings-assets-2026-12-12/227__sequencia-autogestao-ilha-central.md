# 227 — Sequência de autogestão na Ilha Central (Insurgência, 2026-12-12)

> Premissa (220–239): Bevy 0.20.1 **sem playback de vídeo** **[EV]**
> https://docs.rs/bevy/0.20.1/bevy/ · https://docs.rs/crate/bevy/0.20.1/features .
> Sequências = câmeras in-engine por evento, **um sistema só**, puláveis,
> reduzir-movimento; externo de captura (220). `bevy_cutscene 0.1.0` ∝ `^0.19`
> **[EV]** https://crates.io/api/v1/crates/bevy_cutscene/0.1.0/dependencies — 0.20.1 **[NV]**.
> GDD §§5.4/6.2: vitória = **Autogestão na Ilha Central**, ilha convertida, não
> explodida; Sede intacta ao fim. Sem cutscene longa (§5.4) — esta é a exceção
> de desfecho, curta e pulável, não narrativa gravada.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 227__sequencia-autogestao-ilha-central |
| Asset (pt-BR) | Sequência final de autogestão estabelecida (pulso conclusivo) |
| Categoria | vídeo |
| Onda de criação | bloco 220 |
| Prioridade | P0 |
| Depende de (IDs) | 221, Ilha Central + 3 Nós 080–095, bandeiras/painel de Resistência 040–051, pulso VFX 055–066 |
| Bloqueia (IDs) | 220 (clipe final), 228 (fundo da tela de vitória), trailer 229+ |
| Impacto no jogador | imersão + legibilidade do desfecho (a partida terminou, por quê) |
| Esforço estimado | M — 1 trilha longa sobre molde de 222/223; arte de 080–095 é o custo real |
| Estado no repo hoje | ausente — Nós/Ilha Central são primitivas; fim de partida é textual |

## 1. Objetivo e papel no jogo

Encerrar a partida **mostrando** a tese: os 3 Nós convertidos, bandeiras
içadas, papéis no ar no mesmo tick do pulso, Sede de pé ao fundo. A frase
canônica é do log/UI — “Autogestão estabelecida” (GDD §6.2 **[HIPÓTESE]**:
cada Nó −30 de Resistência; pulso seguinte −10 → 0 encerra).

- **Gatilho (evento da sim):** pulso em que Resistência chega a 0 / 3º Nó
  convertido por Propaganda canalizada (20 s, GDD §6.2) **[NV nome do evento;
  regra [HIPÓTESE] do GDD, constantes de `origin/dev` — síntese §0.1]**.
- **Plano(s) (15–20 s, síntese §9):** A (0–6 s) plano aberto da Ilha Central
  intacta, os 3 Nós em quadro (produção/comunicação/segurança); B (6–12 s)
  arco baixo: mastros desfraldam por material de equipe, papéis sobem no tick
  do pulso (900t=30 s de ciclo, síntese §4 — **sem** onda mágica); C (12–17 s)
  grupo ≥2 reunido sob os Nós, Sede intacta ao fundo; D (17–20 s) assenta e
  entrega à tela de vitória (228) sem corte seco.
- **Duração-alvo:** **15–20 s**, pulável desde o frame 1 (pular vai direto a 228).
- **Captions de evento do log:** `[nó de produção — convertido]`,
  `[nó de comunicação — convertido]`, `[nó de segurança — convertido]`,
  `[pulso de autogestão]`, `[autogestão estabelecida]` (do log, síntese §§5–6).
- **Fallback:** reduzir-movimento = plano fixo A (Nós legíveis) + captions +
  texto final; pular = 228 estática. Ausente: vitória só textual (228 cobre o mínimo).

## 2. Direção (visual/sonora/de conteúdo)

Gesso neutro + cor da equipe só no último segundo (GDD §13.3 [HIPÓTESE]).
**LOCKS:** ilha e Sede **intactas** (nunca ruína/explosão), 3 Nós nomeáveis só
em UI/caption, grupo ≥2, gesto coletivo no pulso. **EXCLUDES:** trono/ruína
sagrada (§5.4), onda de energia, coro orquestral, luz isolando um “escolhido”
(§13.5), marca real. Som diegético em camadas por ilha + aplauso contido (§5.1).

## 3. Entregáveis (lista fechada)

1. `seq_autogestao_central` 15–20 s (A→B→C→D) + variante reduzir-movimento.
2. Captions-modelo das 5 linhas do §1 (pt-BR, do log da partida).
3. Captura 220 `autogestao` (horizontal+vertical, sem HUD) + poster sem texto.
4. Ponto de entrega a 228: últimos 2 s reutilizados como fundo da vitória.

## 4. Especificações técnicas

- Trilha do sistema 221; bandeiras com onda procedural e pulso (sino+papéis no
  mesmo tick, síntese §4) via 040–051/055–066. A câmera **não** converte Nó:
  só lê o estado já decidido pela sim.
- Sem vídeo embarcado **[EV]** https://docs.rs/crate/bevy/0.20.1/features ;
  stills `Screenshot` **[EV]**
  https://docs.rs/bevy_render/0.20.1/bevy_render/view/window/screenshot/struct.Screenshot.html
- Regra de vitória é **[HIPÓTESE]** do GDD (§6.2) e a âncora do sim diverge no
  checkout (síntese §0.1): constantes finais **[NV]** até reconciliar — a trilha
  deve aceitar o evento “partida encerrada: autogestão” sem recalculá-lo.

## 5. Caminho de produção

1. Greybox: anel + 3 blocos-Nó + mastros; validar A/B/C/D e zona segura.
2. Ligar ao evento terminal do espelho; testar pular em cada plano.
3. Revisar intacta-a-Sede e leitura dos 3 Nós em stills 1080p/360p.
4. Capturar via 220; entregar cauda a 228. Final após 080–095.

## 6. Licença e proveniência (ação obrigatória)

Como 220 §6: trilha própria; assets em quadro c/ manifesto §11.1 síntese +
snapshot datado; SA/NC/ND/QAL-pacote fora (§0.4). Stems de aplauso/ambientes
por 140–166, não por este briefing.

## 7. Acessibilidade e localização

WCAG 2.2 SC 1.2.2 **[EV]** EN https://www.w3.org/TR/WCAG22/#captions-prerecorded ·
PT-BR https://www.w3.org/Translations/WCAG22-pt-BR/ · FR
https://www.w3.org/Translations/WCAG22-fr/ (camadas de ilha e aplauso legendados).
Desfecho também em texto puro do log (“Autogestão estabelecida”) — sem áudio,
sem cor, a informação permanece (GDD §12.4). Reduzir-movimento elimina arco/
pulso visual; pular preserva o anúncio textual.

## 8. QA — critérios de aceitação (checáveis)

- [ ] 15–20 s medidos, pulável desde frame 1, cauda entrega a 228 sem salto.
- [ ] Sede e ilha intactas em todos os planos; 3 Nós distinguíveis por forma/posição.
- [ ] Captions = log terminal 1:1, incl. `[autogestão estabelecida]`.
- [ ] Nenhuma onda mágica/explosão; papéis só no tick do pulso.
- [ ] Captura 220 + poster arquivados; hash da sim inalterado **[NV até 221]**.

## 9. Riscos, alternativas e pendências [NV]

- Regra de vitória **[HIPÓTESE]** pode mudar no balanceamento (§11 GDD) →
  trilha depende só do evento terminal, não dos −30/−10.
- Ilha Central final atrasar → greybox marcado e re-captura posterior.
- Variante duas Comunas (GDD §6.2) usa a mesma trilha com cor da equipe vencedora.
