# 061 — VFX de conversão de Súdito (para de atacar + recebe panfleto + faixa troca)

> Briefing de asset — Insurgência. TODAS as seções (template `_TEMPLATE-briefing.md`).
> Base: síntese §4 + GDD §4.2/§13.4. **[EV]** visto ao vivo 12/12/2026 · **[NV]** não verificado.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 061__vfx-conversao-sudito |
| Asset (pt-BR) | VFX de conversão de Súdito — cessação de ataque, panfleto recebido, troca de faixa |
| Categoria | vfx |
| Onda de criação | bloco 055–066 |
| Prioridade | P0 |
| Depende de | 057 (folhas) · Súdito-trabalhador/propagandista (070–079) · clipes `talk_loop`/`leaflet_distribute` (030–035) |
| Bloqueia | leitura da vitória ideológica (Propaganda sem combate) |
| Impacto no jogador | legibilidade de gameplay (quem mudou de lado e por quê) + identidade |
| Esforço estimado | M — coreografia de 3 estados sobre o mesmo avatar; reutiliza 057 |
| Estado no repo hoje | ausente **[EV local, síntese §0.2]** |

## 1. Objetivo e papel no jogo

Converter é uma **ação social observável**, não um brilho: o Súdito para de atacar, recebe/distribui
papel, e a faixa muda de cor/forma. Liga: `propaganda` sobre Súdito (conversão 120t; no GDD:
40% neutro por 5s por área, 30 Fôlego **[EV GDD §10.1]**; no sim protótipo `propaganda_ticks` **[EV sim]**)
e Pilar II **[EV GDD §4.2]**: espalhar panfletos que convertem. Sem isto: troca de facção invisível.
Fallback: troca de faixa + ícone de estado (070–079), sem folhas.

## 2. Direção

Três tempos legíveis: (1) ataque cessa e o corpo vira para quem entrega; (2) panfleto nas mãos
(uma folha-mesh de 057, parada); (3) faixa troca de cor **e forma** (entense/emblema geométrico
da nova facção — síntese §2.3: cor nunca sozinha). Paleta §13.3 GDD **[HIPÓTESE]**.
LOCKS: nenhum halo, nenhuma luz no convertido, nenhum feixe Agitador→Súdito.
EXCLUDES: "brainwash" brilhante, coroa de corações, pose de salvador (GDD §13.5: sem heroificação **[EV]**).

## 3. Entregáveis (lista fechada)

1. `vfx/conversao/cessa_ataque` — parada + virada do corpo (sistema de estado, sem partícula).
2. `vfx/conversao/panfleto_na_mao` — folha-mesh fixa na mão por 2s (reusa 057, sem voo).
3. `vfx/conversao/troca_faixa` — troca de malha da faixa (cor+forma por facção) no tick da conversão.
4. `vfx/conversao/marca_estado` — ícone geométrico sobre a cabeça por 1,5s (forma, não texto).

## 4. Especificações técnicas

- Bevy 0.20.1 **[EV síntese §0.3]**; faixa = **malha separada** trocada por sistema (convenção síntese §3);
  panfleto = malha de 057; **sem partículas novas** exceto micro-poeira ≤10 billboards ao receber a folha.
- Emissor (se houver): mão do Súdito, 1 pulso único na entrega.
- Vida/movimento: panfleto na mão 2s; faixa troca instantânea no tick `propaganda_ticks` fim;
  marca de estado 1,5s com raise/fade `Blend` **[EV Bevy]**.
- Orçamento: **≤10 billboards por conversão; 6 Súditos simultâneos = 60 [proposta de arte, NV medição]**.
- Sem Hanabi necessário; micro-poeira pode ir p/ CPU (dispensa spike 005 aqui).

## 5. Caminho de produção

1. Súdito greybox (070–079) com faixa em 2 malhas nomeadas (Comuna/Corporação).
2. Sistema do cliente observa `propaganda_ticks`/estado do espelho → coreografia dos 3 tempos.
3. Folha na mão reusa malha/textura de 057 (greybox branca até 178–189).

Bevy oficial **[EV]**: transparência/fade — https://github.com/bevyengine/bevy/blob/main/examples/3d/transparency_3d.rs ·
eventos de clipe p/ "virar/entregar" — https://github.com/bevyengine/bevy/blob/main/examples/animation/animation_events.rs

## 6. Licença e proveniência

Original (malhas/faixa/folha) → manifesto §11 síntese. Nenhum download. Hanabi não usado;
se a micro-poeira migrar: MIT OR Apache-2.0 **[EV]** https://raw.githubusercontent.com/djeedai/bevy_hanabi/main/Cargo.toml — **[NV spike 005]**.

## 7. Acessibilidade e localização

Legenda equivalente: `[súdito convertido — trabalhador]` + som = silêncio de combate por 2s
(GDD §13.4: recompensa sonora da Propaganda é o silêncio **[EV]**; legenda de áudio §5.2 síntese).
Daltonismo: faixa troca **forma+emblema**, ícone por estado; nunca só terracota×grafite.
Escala 200%: marca de estado cresce com RemSize. pt-BR: glossar nenhum termo novo.

## 8. QA — critérios de aceitação

- [ ] Os 3 tempos ocorrem no mesmo tick da conversão do espelho (captura sequencial).
- [ ] Nenhum brilho/halo/feixe em nenhuma captura (checklist §2); faixa legível a 16 px **[NV até ícone]**.
- [ ] ≤10 billboards/conversão medido em engine **[proposta, NV medição]**.
- [ ] Reconversão (dano 90t) desfaz a faixa sem folha nova — estado volta por malha.
- [ ] Legenda presente com áudio desligado; zero mudança no hash do `sim`.

## 9. Riscos, alternativas e pendências [NV]

- Valor 40%/5s do GDD × protótipo 120t do sim divergem **[NV]** — VFX lê estado, não número.
- Faixa final por função depende de 070–079 **[NV]** → nasce sobre greybox.
- Multidão convertendo junto pode pulsar demais **[proposta, NV]** → marca de estado com teto visual de 6.
