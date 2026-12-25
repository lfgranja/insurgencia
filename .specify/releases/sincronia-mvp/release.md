# Release R7 — sincronia-mvp (144)

**SemVer:** MINOR (comportamento de regra do MVP alinhado ao GDD §16.3/§16.4 e constante pública adicionada; pacotes permanecem `0.1.0`).
**Data:** 2026-12-25

## Changelog

- `sim`: `SINALIZADORES_SINCRONIA = 2`; `registrar_sinalizacao_sincronia` inicia o desafio com 2 peers distintos na janela de 150 ticks (5 s), mantendo `TICKS_JANELA_SINCRONIA`; entrada escalonada e gás inalterados. Produção (3) segue em `modulos/base/regras.cfg`, não lido pelo motor.
- `sim`/`servidor` (testes): 2 sinais iniciam; peer repetido não; sinais espaçados iniciam; terceiro peer não cria segundo desafio; silenciado não sinaliza; rede cobre 2 peers/terceiro excedente/entrada pingada com 2 clientes.
- `cliente`: HUD `SINCRONIA x/2` com 2 pips e sucesso `2/2`; `linha_sincronia_hud` deriva de `SINALIZADORES_SINCRONIA`; rodízio solo 1↔2; scaffold P3 removido (só existia para os 3 sinalizadores).
- Evidências: capturas reais antes/depois em venue headless descartável (`docs/evidencias/ciclo-144-sincronia-mvp/`) e mídia didática MDMV (`docs/media/sincronia-mvp/`).

## Rastreabilidade

- FR-144-001..006, T001–T012, SC-144-001..004. R6 N/A (constituição v1.2.2).

## Rollback

Reverter o commit da feature e artefatos/mídia; sem migração ou estado persistido.

## Comunicação

- PR para `dev` com mídia visual MDMV e capturas antes/depois; após merge, reconciliação e promoção `dev → main` (Tier 4 SWE).
