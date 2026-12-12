# Intake enxuto — mapa-escala (fluxo de correção)

- **Slug**: mapa-escala
- **Created**: 2026-12-12
- **Source**: ressalvas da validation/evidence do ciclo 073 + capturas do PR #107
- **Type**: fix

## Idea (as captured)

Os nós do mapa de rotas (`M`) aparecem vazios (só segmentos de borda) nas
capturas do 073, a 800×600 as superfícies se sobrepõem, e a barra de
canalização nunca foi provada em tela. Corrigir o mapa, mitigar a escala
a 800px e provar (ou refutar com causa) a canalização.

## Restated

Defeitos visuais nomeados e medidos no ciclo anterior entram num ciclo
corretivo direto, com diagnóstico por bisect antes de qualquer fix.

## Origin & Context

- **Raised by**: evidência do ciclo 073 (evidence P5/P6/P8 `[NV]`, README
  de evidências, adversarial pós-072)
- **Trigger**: screenshots do PR #107 revisadas pelo operador

## First-Glance Unknowns

- [NEEDS CLARIFICATION: causa-raiz do fill/rótulo ausente no mapa M — código vs venue de captura (respondida por bisect no ciclo: visibilidade herdada)]
- [NEEDS CLARIFICATION: destino válido para a barreira de teste — explorar no diagnóstico (respondida: recusas demonstradas em log)]
