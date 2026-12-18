# 066 — VFX do pulso de autogestão (sino + bandeiras + papéis no mesmo tick, sem onda mágica)

> Briefing de asset — Insurgência. TODAS as seções (template `_TEMPLATE-briefing.md`).
> Base: síntese §4 + GDD §4.2/§13.4. **[EV]** visto ao vivo 12/12/2026 · **[NV]** não verificado.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 066__vfx-pulso-autogestao |
| Asset (pt-BR) | VFX do pulso de autogestão — sino, bandeiras e papéis comemorativos no tick do ciclo de 30s |
| Categoria | vfx |
| Onda de criação | bloco 055–066 |
| Prioridade | P1 |
| Depende de | 057 (folhas) · bandeiras/mastros (040–051) · sino de ilha (140–157 áudio) · evento do pulso no espelho |
| Bloqueia | compreensão do ciclo de 30s (renda/conversão passiva no mesmo instante) |
| Impacto no jogador | legibilidade de gameplay (o relógio do jogo) + identidade coletiva |
| Esforço estimado | M — coreografia de 1 tick reaproveitando 057 + bandeiras existentes; sem emissor novo |
| Estado no repo hoje | ausente **[EV local, síntese §0.2]** |

## 1. Objetivo e papel no jogo

A cada **30s** o Núcleo resolve renda, surgimento e conversão passiva **no mesmo instante** —
o pulso precisa ser **visto** como evento do mundo, não ouvido como trilha:
sino toca, bandeiras tremulam juntas, folhas sobem dos mastros **no mesmo tick**.
Liga: GDD §7 (pulso a cada 30s **[EV GDD]**; 900t a 30Hz — aritmética do protótipo **[EV sim: `TICKS_POR_NIVEL=900`]**,
sem canonizar a constante) e vitória final no pulso (`resistencia_pre_pulso` → vitória **[EV sim `origin/dev`]**).
Sem isto: ciclo invisível = economia incompreensível. Fallback: bandeiras + sino sem folhas.

## 2. Direção

Comemoração **coletiva e material**: pano tremulando, papel voando, som de sino/apito do mundo.
LOCKS: tudo no **mesmo tick** do pulso; nenhum anel/onda saindo da Ilha Central, nenhum feixe,
nenhuma luz de "level up". EXCLUDES: onda de choque luminosa, aurora, partículas subindo em espiral,
sting orquestral (GDD §13.4 proíbe trilha épica **[EV GDD]**).

## 3. Entregáveis (lista fechada)

1. `vfx/pulso/folhas_mastros` — 20–40 folhas-mesh (057) soltando dos mastros da ilha no tick.
2. `vfx/pulso/tremulo_bandeiras` — pulso de amplitude da onda das bandeiras por 1,5s (malha existente).
3. `vfx/pulso/sino_marca` — badalada visual do sino (balanço) sincronizada ao tick (som = 140–157).
4. `vfx/pulso/pulso_final` — variante da vitória: folhas ×2 + bandeiras desfraldadas (sem explosão).

## 4. Especificações técnicas

- Bevy 0.20.1 **[EV síntese §0.3]**; folhas = **malha** (057); bandeiras = malha com onda procedural
  existente (síntese §3.6: 6 segmentos c/ pivô **[EV como spec da síntese]**); **sem billboard novo**.
- Emissor: mastros/bandeiras da ilha convertida (pontos nomeados do prop).
- Vida/movimento: folhas voam 2–4s e pousam (reusa voo de 057); tremulo de bandeira 1,5s com decaimento.
- Orçamento: **≤40 folhas-ilha no pulso comum, ≤80 no pulso final [proposta de arte, NV medição]**;
  12 ilhas juntas = teto global 240 folhas **[proposta, NV]** — acima disso, só bandeiras.
- Sincronia: client lê o tick do pulso no espelho e dispara tudo no mesmo frame de apresentação
  (determinismo do sim intocado — síntese §6 **[EV como regra]**).

## 5. Caminho de produção

1. Reusar voo/pouso de 057 com origem nos mastros; bandeiras ganham envelope de amplitude por evento.
2. Sino como prop (040–051 **[NV]**) com pivô de balanço; som/legenda vêm de 140–157.
3. Pulso final = mesmos sistemas com multiplicador (sem código de "explosão").

Bevy oficial **[EV]**: eventos/disparo por tick —
https://github.com/bevyengine/bevy/blob/main/examples/animation/animation_events.rs ·
transparência p/ fade das folhas pousadas —
https://github.com/bevyengine/bevy/blob/main/examples/3d/transparency_3d.rs
Afirmação física: nenhuma externa (pano/papel são procedurais); exemplos acima são **[EV]** de API.

## 6. Licença e proveniência

Original (reuso de 057/bandeiras) → manifesto §11 síntese. Hanabi não usado; se folhas virarem GPU:
MIT OR Apache-2.0 **[EV]** https://raw.githubusercontent.com/djeedai/bevy_hanabi/main/Cargo.toml — **[NV spike 005]**.

## 7. Acessibilidade e localização

Legenda equivalente: `[pulso de autogestão — ciclo concluído]` + contador do ciclo no HUD
(30s → 0) **sempre visível** — o VFX é confirmação, nunca a única fonte. Daltonismo: pano+papel+sino
(formas), cor redundante. Reduzir movimento: sem folhas, só sino+bandeira em fade.
Fotossensibilidade: sem flash/pulso de luz. Escala 200%: contador em RemSize.
pt-BR: glossar nenhum termo novo ("pulso" já é do GDD **[EV]**).

## 8. QA — critérios de aceitação

- [ ] Sino+bandeiras+folhas no **mesmo tick** do pulso do espelho (captura); onda mágica ausente (§2).
- [ ] ≤40 folhas/ilha (comum) e ≤80 (final) contados em engine **[proposta, NV medição]**.
- [ ] Pulso final distingue-se do comum sem explosão/luz (§3 item 4).
- [ ] Contador 30s do HUD bate com o tick (tolerância ±1 frame de apresentação).
- [ ] Zero mudança no hash do `sim`; nenhuma mudança de regra por causa do VFX.

## 9. Riscos, alternativas e pendências [NV]

- Mastros/bandeiras finais **[NV]** (040–051) → nasce sobre greybox de mastro.
- 12 ilhas pulsando juntas estouram CPU de folhas-mesh **[proposta, NV]** → teto global da §4 + LOD por distância.
- Constante 900t é do protótipo **[NV reconciliação âncora]** → VFX lê o evento do espelho, não o número.
