# Spec — Escala responsiva 800px (ciclo 075)

- **Feature**: 075-escala-800
- **Tipo**: CORREÇÃO (limitação conhecida do 074)
- **Base**: `origin/dev` @ `c603a3b` (073+074 mergeados; promoção #109 mergeada pelo SWE em `main`)
- **Preservado**: layout e comportamento a 1280×720 idênticos ao 074; sim/hash intocados.

## Requisitos

- **FR-075-1 — Fator responsivo puro**: `fator_escala_responsiva(largura)`
  na lib do cliente: `< 900px → 0.78`, senão `1.0`, com testes de fronteira.
- **FR-075-2 — Aplicação em runtime + modo compacto**: sistema dedicado
  lê a largura da janela primária e ajusta `UiScale` (+ translações de
  centragem do medidor e do mapa de rotas, que são Px) quando o fator
  muda. Abaixo de 900px (modo compacto): feed oculto, fileira de slots
  sobe para cima do minimapa/recursos e o painel principal ganha teto
  de altura de 58% (dica completa continua no debug).
- **FR-075-3 — 800×600 sem sobreposição de caixas primárias**: painel
  principal, minimapa, feed, slots, molduras, recursos e medidor sem
  interseção de caixas a 800×600 (aritmética das constantes + captura
  headless), e sem regressão a 1280×720 (captura).
- **FR-075-4 — Higiene**: tasks do 074 marcadas como concluídas.

## Fora de escopo

Redesenho de layout, customização persistente/escala pelo usuário,
pausa/velocidade, lentes, rede, sim/hash, assets.

## Aceite

1. A 800×600: zero interseção entre as caixas primárias nomeadas na
   FR-075-3 (aritmética com `UiScale` 0,78 + captura).
2. A 1280×720: captura inicial equivalente à do 074 (sem regressão visual
   nem de comportamento; `UiScale` permanece 1.0).
3. `./verify.sh` verde local e CI verde no head exato; ACR ≤2 rodadas.
