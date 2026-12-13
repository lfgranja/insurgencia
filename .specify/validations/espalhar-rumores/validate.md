# Validate (R4) — espalhar-rumores

**Estado: aprovado com ressalvas.** Aprovado para `release.md` e PR.

## Conferência contra a spec (FR-084-1..5)

- FR-084-1: token `espalhar_rumores` (19→20), destino obrigatório, custo
  30, alcance 10m, recarga 480, nível 3, recusas tipadas
  (`DestinoInvalido`/`FolegoInsuficiente`/`RumoresEmRecarga`) `[EV]`.
- FR-084-2: área ≤5m do destino com `confuso_ticks` atribuído 120 (elite
  60, campo novo default false); decay pré-`fase_skills` com marcas `[EV]`.
- FR-084-3: confuso ataca o outro PNJ ativo mais próximo ≤2m (dano 8,
  desempate distância→id) e nunca um jogador; expirou, volta ao alvo
  jogador `[EV]` (3 testes de fase).
- FR-084-4: `rumores_recarga_ticks` e `confuso_ticks`/`elite` no hash
  canônico ao fim dos registros `[EV]`.
- FR-084-5: tecla `Z` no PNJ mais próximo ≤10m + 7º slot; largura da
  fileira 512→596px de layout na geometria vertical `[EV]` (capturas).

## Ressalvas (não bloqueiam R4)

1. Elite é só o campo/decay: nenhum seed de fábrica é elite neste ciclo.
2. Confusão não tem marca visual nos cones 3D (fora do escopo); prova é
   comportamental + slot em recarga.
3. Fileira mais larga (596px) entra na geometria vertical existente; os
   testes de interseção (079) seguem verdes nos tamanhos cobertos.
4. Silêncio não bloqueia (molde da análise, deliberado). R6 não
   executável (BF-007).
