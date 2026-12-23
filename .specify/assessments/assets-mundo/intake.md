# Intake - aplicação dos assets do mundo

- **Slug**: assets-mundo
- **Data**: 2026-12-23
- **Origem**: continuidade do P0 do operador ("aplicar os assets ao que já está implementado"), após a fatia de personagens (spec 136).

**Desvios**: rota curta declarada - escopo único (props/marcadores do mundo), autor único, sem fan-out de pesquisa (fontes locais: `assets/` e o GDD).

## Problema

O cliente continua desenhando cilindros, cones e esferas para barreira, ponte, nó de controle, alavanca e ponto de coleta, embora `assets/modulos/insurgencia-vanilla/mapas/` version já os GLB correspondentes (regenerados com PBR em 2026-12-23).

## Escopo desta fatia

- `MarcadorNo` → `no_controle_central.glb`
- `MarcadorAlavanca` → `alavanca_base.glb`
- `MarcadorPonto` → `ponto_coleta_caixote.glb`

Fora desta rodada: `Barreira`/`Ponte` (estados por PV, próxima fatia), PNJ/súdito/avatar (fatia 136 já entregue), texturas, áudio e UI.
