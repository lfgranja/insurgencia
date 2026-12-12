# Validate (R4) — escala-800

**Estado: aprovado com ressalvas.** Aprovado para `release.md` e PR.

## Conferência contra a spec (FR-075-1..4)

- FR-075-1: `fator_escala_responsiva` puro (<900 → 0,78) com testes de
  fronteira verdes `[EV]`.
- FR-075-2: sistema `responsivo_escala` ajusta `UiScale` e as translações
  Px de medidor/mapa ao cruzar 900px; modo compacto oculta o feed, eleva
  os slots e limita o painel a 58% — tudo só no ramo compacto `[EV]`.
- FR-075-3: a 800×600, captura headless sem interseção entre caixas
  primárias (painel, minimapa, feed oculto, slots, molduras, recursos,
  medidor) `[EV]`; a 1280×720 layout do 074 inalterado `[EV]`.
- FR-075-4: higiene do 074 (tasks marcadas) incluída neste ciclo `[EV]`.

## Ressalvas (não bloqueiam R4)

1. A 800px o texto efetivo é ~14px (18×0,78) — trade-off proporcional
   documentado; o piso de 18px vale a ≥900px.
2. Barras dos slots “H Vandal.”/“E Armad.” desalinham (rótulos de 2
   linhas) — cosmético, sem sobreposição entre superfícies.
3. Translações Px escalam automaticamente com o `UiScale` (resolução em
   `bevy_ui`); o medidor é deslocado de propósito no compacto para não
   tocar o painel — centragens das demais superfícies não mudam.
4. Custo ms/frame `[NV]` sem profiling. R6 não executável (BF-007).
