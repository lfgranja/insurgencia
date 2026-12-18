# 058 — VFX de escudo físico (escudo-piquete + trinca por absorção)

> Briefing de asset — Insurgência. TODAS as seções (template `_TEMPLATE-briefing.md`).
> Base: síntese §4 + GDD §4.2/§13.4. **[EV]** visto ao vivo 12/12/2026 · **[NV]** não verificado.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 058__vfx-escudo-fisico |
| Asset (pt-BR) | VFX do Escudo de Milícia — escudo físico erguido, trinca crescente, faixa de absorção |
| Categoria | vfx |
| Onda de criação | bloco 055–066 |
| Prioridade | P0 |
| Depende de | prop escudo-piquete do Guerreiro (070–079) · 055 (só p/ poeira de impacto) · spike 005 **[NV spike 005]** |
| Bloqueia | leitura de proteção no gás (059) e na Greve/sabotagem (062) |
| Impacto no jogador | legibilidade de gameplay (quem está protegido, quanto resta) |
| Esforço estimado | S — malha do escudo já existe como prop; VFX = trinca por estado + recuo seco |
| Estado no repo hoje | ausente **[EV local, síntese §0.2]** |

## 1. Objetivo e papel no jogo

Mostrar um escudo **material** absorvendo dano: escudo-piquete retangular levantado, trinca que
cresce com a absorção, recuo seco a cada impacto. Liga: comando `escudo` do sim
(`escudo_pv`, `escudo_ticks`, `escudo_alvo` **[EV sim `origin/dev`]**) e GDD §10.6 W do Guerreiro:
250 de absorção/5s, +15% resistência a dano contínuo **[EV GDD, valores [HIPÓTESE]]**.
Sem isto: invulnerabilidade invisível (ou bolha mágica — proibida). Fallback: escudo-piquete
greybox + faixa de PV no HUD.

## 2. Direção

Escudo de tábuas/composto liso (Comuna × Corporação: geometria própria, síntese §2.3), nunca bolha,
nunca campo de energia. Impacto = poeira/lasca no ponto + trinca nova na face. Paleta: material
do escudo dessaturado; trinca = linha escura (forma, não cor de alerta).
LOCKS: absorção lida por **trinca+faixa segmentada**, nunca só por brilho. EXCLUDES: bolha,
hexágono sci-fi, aura no portador, som de "power-up".

## 3. Entregáveis (lista fechada)

1. `vfx/escudo/trinca_t1` — microtrinca (absorção 1–33%).
2. `vfx/escudo/trinca_t2` — trinca ramificada (34–66%).
3. `vfx/escudo/trinca_t3` — trinca extensa + lasca faltando (67–100%/expirando).
4. `vfx/escudo/impacto_poeira` — burst curto de poeira/lasca no ponto de contato (reusa 056).
5. `vfx/escudo/faixa_segmentada` — 5 segmentos de absorção na borda do escudo (forma+número visual).

## 4. Especificações técnicas

- Bevy 0.20.1 **[EV síntese §0.3]**; escudo/trinca = **malhas separadas** trocadas por sistema
  (convenção síntese §3: estados = malhas, não morph).
- Emissor impacto: ponto de contato no escudo; poeira **billboard** 6–14/partícula-impacto,
  vida 0,3–0,6s **[proposta de arte, NV medição]**.
- Movimento: recuo do escudo 0,04m por impacto (decaimento 120ms); sem voo de partículas além do contato.
- Orçamento: ≤14 billboards/impacto, máx. 3 impactos/escudo/segundo sustentado **[proposta, NV medição]**;
  trinca = decal/malha fina sobre a face (sem textura >512²: decal 512² **[NV até 170–177]**).
- Transparência ao expirar: fade `Blend` de 0,3s **[EV Bevy transparency_3d]**.

## 5. Caminho de produção

1. Prop escudo-piquete greybox (070–079) → marcar sockets de trinca (Blender, nomes estáveis).
2. Trincas T1–T3: linhas originais em Krita sobre a face (decal fino), 3 estados.
3. Sistema do cliente troca a malha por `escudo_pv`/inicial do espelho; impacto reusa 056.

Bevy oficial **[EV]**: https://github.com/bevyengine/bevy/blob/main/examples/3d/transparency_3d.rs ·
eventos de animação p/ impacto no frame do contato —
https://github.com/bevyengine/bevy/blob/main/examples/animation/animation_events.rs

## 6. Licença e proveniência

Original (prop + decal Krita) → manifesto §11 síntese. Hanabi só se o burst de impacto migrar p/ GPU:
MIT OR Apache-2.0 **[EV]** https://raw.githubusercontent.com/djeedai/bevy_hanabi/main/Cargo.toml — **[NV spike 005]**.

## 7. Acessibilidade e localização

Legenda equivalente: `[escudo — 180/250]` no HUD do portador + log ao quebrar/expirar.
Daltonismo: trinca + 5 segmentos (forma), cor redundante. Escala 200%: faixa vira número grande.
Reduzir movimento: recuo desligado, trinca instantânea. pt-BR: glossar "decal (adesivo gráfico na face)" se for ao material final.

## 8. QA — critérios de aceitação

- [ ] T1/T2/T3 batem com `escudo_pv` restante em captura nativa (±1 segmento).
- [ ] Nenhuma bolha/aura em nenhuma captura (checklist visual §2).
- [ ] Impacto ≤14 billboards medido em engine **[proposta, NV medição]**.
- [ ] Escudo em aliado (não só si) mostra trinca igual; nunca dois alvos ao mesmo tempo (GDD §10.6 **[EV]**).
- [ ] Licença original registrada; decal dentro do teto de textura do pacote (§14.1 GDD: ≤2048²).

## 9. Riscos, alternativas e pendências [NV]

- Prop final do escudo ainda **[NV]** (070–079) → trinca nasce sobre greybox.
- Valor 250/5s é **[HIPÓTESE]** GDD/sim protótipo — VFX parametriza por fração, não por número fixo.
- Decal fino pode z-fightar **[NV]** → offset 2mm da face ou malha de trinca separada.
