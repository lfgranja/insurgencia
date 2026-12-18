# 056 — VFX de construção: poeira de canteiro + lascas balísticas

> Briefing de asset — Insurgência. TODAS as seções (template `_TEMPLATE-briefing.md`).
> Base: síntese §4 + GDD §4.2/§13.4. **[EV]** visto ao vivo 12/12/2026 · **[NV]** não verificado.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 056__vfx-construcao-poeira |
| Asset (pt-BR) | VFX de construção — burst de poeira de canteiro + lascas de madeira/pedra |
| Categoria | vfx |
| Onda de criação | bloco 055–066 |
| Prioridade | P0 |
| Depende de | 055 (canalização) · props barricada/ponte/oficina (040–051) · spike 005 **[NV spike 005]** |
| Bloqueia | feedback de conclusão de `construir_barreira`/`construir_ponte` |
| Impacto no jogador | legibilidade de gameplay (obra concluída/danificada) + imersão |
| Esforço estimado | M — reaproveita emissor de 055 + 1 burst de conclusão + lascas-mesh instanciadas |
| Estado no repo hoje | ausente **[EV local, síntese §0.2]** |

## 1. Objetivo e papel no jogo

Marcar o ato material de construir: pancadas durante a canalização, **burst de poeira ao concluir**,
lascas que voam e pousam. Liga: `construir_barreira` (20 Materiais, 200 PV, 360t no protótipo — **[EV sim `origin/dev`]**,
valores [HIPÓTESE] de protótipo), `construir_ponte` (15 Materiais, 60 PV, 1350t), Oficina de Campo (Artesão W, GDD:
2s canalização, 20 Materiais, raio 5m, 45s **[EV GDD §10.2]**). Sem isto: estrutura surge sem causa visível
(viola Pilar II, GDD §4.2 **[EV]**: toda ação com causa observável). Fallback: poeira de 055 + escala da
malha da estrutura (greybox §13.2 GDD).

## 2. Direção

Núcleo: nuvem cinza-marrom saindo da base/juntas da estrutura nova + lascas-mesh (tábua/pedra) em parábola.
Paleta: poeira = cor do material (terra/madeira/concreto), opaca no núcleo, transparente na borda.
LOCKS: lascas obedecem gravidade e pousam (não desaparecem no ar); poeira decanta, não sobe em espiral.
EXCLUDES: faísca de solda em obra de madeira, anel de energia ao concluir, "nível up" luminoso.

## 3. Entregáveis (lista fechada)

1. `vfx/construcao/burst_conclusao` — burst único de poeira billboard na base (concluir obra).
2. `vfx/construcao/lascas_balisticas` — pool de lascas-mesh (madeira ×6 variantes, pedra ×4) com rotação.
3. `vfx/construcao/poeira_juntas_loop` — vazamento fino nas juntas durante os primeiros 3s pós-obra.
4. `vfx/construcao/pouso_poeira` — decal circular de poeira assentada (fade 10s) **[NV decal — ver 170–177]**.

## 4. Especificações técnicas

- Formato Bevy 0.20.1 **[EV síntese §0.3]**; Hanabi GPU **ou** CPU `Mesh3d` **[NV spike 005]**.
- Emissores: (a) base da estrutura (anel Ø = pegada), (b) ponto de impacto da ferramenta por golpe.
- Partículas: poeira = **billboard** radial; lascas = **malha (mesh)** instanciada (precisam girar/pousar).
- Vida/movimento: poeira 0,8–2,2s, velocidade 0,5–1,5 m/s radial + subida curta e decantação lenta
  (física: poeira fina decanta devagar — Hilti PT **[EV]**, §5); lasca = projétil balístico com gravidade
  9,8 m/s², vida até pousar (0,5–1,4s típico) **[proposta, NV medição]**.
- Orçamento: burst ≤160 billboards + ≤24 lascas-mesh/obra; juntas ≤40/s **[proposta de arte, NV medição]**.
- Textura poeira: radial 256² PNG RGBA original; lascas ≤40 tris cada (primitivas).

## 5. Caminho de produção

1. Reusar emissor/pulso de 055; adicionar burst de conclusão disparado pelo evento "obra pronta" do espelho.
2. Lascas: primitivas Blender/procedural (sem download), materiais por cor sólida (greybox §13.2).
3. Validar pouso/colisão simples com o chão (y=0 do alvo) em engine.

Fontes físicas **[EV]**: Hilti Brasil — poeira de construção nasce de corte/perfuração/quebra; partículas
<10µm = poeira fina; 0,1µm pode levar >12 dias p/ assentar de 1m —
https://www.hilti.com.br/content/hilti/W2/BR/pt/business/business/safety/dust.html
Bevy oficial **[EV]**: https://github.com/bevyengine/bevy/blob/main/examples/3d/transparency_3d.rs ·
https://github.com/bevyengine/bevy/blob/main/examples/animation/animation_events.rs

## 6. Licença e proveniência

Original procedural → manifesto §11 síntese. Poeira/lascas sem fonte externa.
Hanabi (se usado): MIT OR Apache-2.0 **[EV]** https://raw.githubusercontent.com/djeedai/bevy_hanabi/main/Cargo.toml ·
**adoção [NV spike 005]**. Snapshot datado obrigatório antes de embarcar.

## 7. Acessibilidade e localização

Legenda equivalente: `[obra concluída — barricada]` + log com PV; HUD de recursos mostra −20 Materiais.
Daltonismo: conclusão lida por forma (estrutura de pé) + poeira, nunca só por cor do burst.
Reduzir movimento: burst vira fade único ≤300ms. Escala 200% sem mudar o burst.
pt-BR: glossar "instanciada (cópias da mesma malha)" na 1ª ocorrência do material final, se usado.

## 8. QA — critérios de aceitação

- [ ] Burst só no tick de conclusão da obra no espelho; nunca em canalização cancelada.
- [ ] Lascas pousam no chão e somem por fade (0,3s), sem atravessar o piso.
- [ ] Contagem ≤160 billboards + ≤24 lascas/obra medida em engine **[proposta, NV medição]**.
- [ ] Screenshot nativo: poeira não cobre a estrutura nova a ponto de esconder silhueta/cor de estado.
- [ ] Sem licença pendente: tudo original ou Hanabi com snapshot §6.

## 9. Riscos, alternativas e pendências [NV]

- Hanabi × pin **[NV spike 005]** → fallback CPU (burst menor, lascas iguais).
- Decal de poeira assentada depende de 170–177 **[NV]** → pode nascer só como fade do burst.
- Ponte em construção sobre água: lascas caem na água → variante respingo = 065.
