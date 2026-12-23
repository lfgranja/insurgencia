# Intake - estruturas 3D com estado

- **Slug**: assets-estruturas
- **Data**: 2026-12-23
- **Origem**: continuidade do P0 de aplicação de assets (fatias 136 personagens, 138 props estáticos).

**Desvios**: rota curta declarada - escopo único (barreira e ponte do cliente), autor único, sem fan-out; fontes locais (`assets/` e o código do espelho).

## Problema

`Barreira` e `Ponte` são desenhadas como cilindros, embora `assets/.../mapas/` versiona `barricada_{intacta,danificada,destruida}.glb` e `ponte_{pronta,danificada,terco_2,terco_1,esqueleto,destruida_flutuante}.glb`. O estado do jogo já existe (PV/ticks), mas o visual não o expressa.

## Escopo desta fatia

- Barreira: modelo por PV (intacta/danificada).
- Ponte: modelo por PV (pronta/terço 2/terço 1/esqueleto).
- Helper puro de mapeamento PV → modelo, testado.

Fora: texturas, áudio, UI e demais estruturas.
