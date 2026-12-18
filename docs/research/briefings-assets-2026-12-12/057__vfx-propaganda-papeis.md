# 057 — VFX de Propaganda: folhas de papel que voam e pousam

> Briefing de asset — Insurgência. TODAS as seções (template `_TEMPLATE-briefing.md`).
> Base: síntese §4 + GDD §4.2/§13.4. **[EV]** visto ao vivo 12/12/2026 · **[NV]** não verificado.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 057__vfx-propaganda-papeis |
| Asset (pt-BR) | VFX de Propaganda — enxame de folhas A4 originais (malha) com flutter |
| Categoria | vfx |
| Onda de criação | bloco 055–066 |
| Prioridade | P0 |
| Depende de | templates de cartaz/panfleto 178–189 (**[NV]** até lá: texto borrado original) · 055 · spike 005 p/ poeira de apoio **[NV spike 005]** |
| Bloqueia | leitura da conversão (061) e do pulso (066) |
| Impacto no jogador | legibilidade de gameplay (área/papel atingido) + identidade materialista |
| Esforço estimado | M — malha folha instanciada + voo procedural (flutter) reaproveitável em 061/066 |
| Estado no repo hoje | ausente **[EV local, síntese §0.2]** |

## 1. Objetivo e papel no jogo

Tornar visível a ação social material da Propaganda: panfletos lançados à mão que voam,
tocam Súditos/jogadores e pousam no chão. Liga: comando `propaganda`/`propaganda_no` (conversão
120t; reversão de dano 90t — **[EV síntese §4/AGENTS sim]**) e GDD §10.1 W do Intelectual:
30 Fôlego, 0,5s de arremesso, 12m, área Ø4m **[EV GDD]**. Pilar II **[EV GDD §4.2]**: efeito =
papel físico, sem feitiço. Sem isto: conversão acontece invisível. Fallback greybox: folhas
como planos brancos procedurais sem texto (síntese §8.2 exige template Inkscape depois).

## 2. Direção

Folha A4 (0,21×0,297m) com texto borrado original (manchas, nunca texto gerado por IA legível —
síntese §8: "texto nunca em modelo de imagem"). Voo: flutter (torção + queda em zigue-zague),
pouso plano ou encostado. Paleta: papel quente × tinta grafite/terracota por facção (faixa, §13.3 **[HIPÓTESE GDD]**).
LOCKS: papel é **malha (mesh)**, nunca billboard (billboard de folha lê como poeira).
EXCLUDES: confete brilhante, coroa de vento mágica, holograma, folhas que sobem sozinhas.

## 3. Entregáveis (lista fechada)

1. `vfx/propaganda/folha_a4_mesh` — malha folha 2 triângulos c/ leve entorse, textura borrada original 256×362.
2. `vfx/propaganda/voo_flutter` — trajetória procedural (torção senoidal + arrasto) até pouso.
3. `vfx/propaganda/pouso_camada` — folhas pousadas persistem 20s e somem por fade (pool limitado).
4. `vfx/propaganda/bourra_poeira_apoio` — micro-poeira de papel (≤20 billboards) no arremesso **[proposta, NV]**.

## 4. Especificações técnicas

- Bevy 0.20.1 **[EV síntese §0.3]**; folhas = `Mesh3d` instanciado CPU (não Hanabi — malha precisa
  de rotação/pouso físico); poeira de apoio pode usar Hanabi se spike 005 aprovar **[NV spike 005]**.
- Emissor: mão do Intelectual (socket `Tool_R`), leque cônico ±30°, velocidade 3–6 m/s.
- Vida/movimento: voo 1,5–4s até pouso; flutter por torção + sustentação decrescente;
  pouso = plano no chão (normal ±15°). Física narrativa: folha plana cai devagar e oscila —
  modelada proceduralmente, **sem afirmação física adicional** além da observação comum (sem [EV] externo).
- Orçamento: **30–60 folhas-mesh por uso (síntese §4 [EV como proposta da síntese])**, pool de pousadas
  ≤120 no mundo **[proposta de arte, NV medição]**; textura 256×362 PNG por facção (2 texturas).
- Colisão: pouso por altura do terreno do alvo (sem física engine **[NV]** — usar y do chão do espelho).

## 5. Caminho de produção

1. Greybox imediato: planos brancos procedurais (2 tris) — entrega o canal/projectile antes do template final.
2. Template final: Inkscape (síntese §8.2, COM-1/COM-2/CORP-1) → PNG 2× + SVG fonte fora do pacote.
3. Voo procedural em código; pouso + fade por sistema do cliente (espelho local, nunca no `sim`).

Bevy oficial **[EV]**: eventos de animação p/ disparar o arremesso no frame do gesto de arremesso —
https://github.com/bevyengine/bevy/blob/main/examples/animation/animation_events.rs ·
transparência p/ fade de pouso — https://github.com/bevyengine/bevy/blob/main/examples/3d/transparency_3d.rs

## 6. Licença e proveniência

Folha/texturas: **originais** (Inkscape/Krita, texto borrado sem marca real) → manifesto §11 síntese.
Nenhum cartaz histórico/WPA embutido sem contexto (síntese §8.2). Hanabi só p/ micro-poeira:
MIT OR Apache-2.0 **[EV]** https://raw.githubusercontent.com/djeedai/bevy_hanabi/main/Cargo.toml — **[NV spike 005]**.

## 7. Acessibilidade e localização

Legenda equivalente: `[panfletos lançados — área 4m]` no arremesso; `[conversão em curso]` na área.
Informação nunca só no papel: HUD/log repetem a mesma frase (síntese §8.2: `alt_text` no manifesto
+ mesma frase no HUD/log). Daltonismo: facção por faixa geométrica + ícone, nunca só cor da folha.
Reduzir movimento: voo vira arco curto sem torção. Baixa visão: folhas têm borda grossa (contorno).
pt-BR: glossar "flutter (torção oscilante da folha)" na 1ª ocorrência, se o termo for ao material final.

## 8. QA — critérios de aceitação

- [ ] 30–60 folhas por uso contadas em engine; pouso no chão sem atravessar geometria visível.
- [ ] Nenhuma folha com texto legível de IA/marca real (revisão visual contra §2).
- [ ] Pool de pousadas ≤120 **[proposta, NV medição]**; fade sem piscar (transparência `Blend` **[EV Bevy]**).
- [ ] Arremesso dispara no evento do clipe `leaflet_throw` **[NV até rig 030–035]**, fallback timer 0,5s (GDD).
- [ ] Licenças originais registradas; template Inkscape arquivado fora do pacote com hash.

## 9. Riscos, alternativas e pendências [NV]

- Templates finais (178–189) ainda não existem **[NV]** → greybox branco é o entregável do spike.
- Vento ambiente não existe no sim **[NV]** → voo 100% procedural do cliente; nunca entra no hash.
- Folhas pousadas em água (Delta) → reusar 065 (flutua/afunda) **[NV]**.
