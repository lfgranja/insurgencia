# Release R7 - ataque-forte-canalizacao

**SemVer:** PATCH (regra de combate no núcleo determinístico). Pacotes permanecem `0.1.0`.

**Data:** 2026-12-24

## Changelog

- `sim`: `atacar_forte` passa a exigir 1,2 s de canalização (36 ticks) antes de aplicar `DANO_ATAQUE` e entra em recarga de 6 s (180 ticks), recusando novos usos com `CodigoRecusa::AtaqueForteEmRecarga`; mover cancela a canalização (GDD §16.3/§16.4, números `[HIPÓTESE]`).
- `sim`: `hash_estado()` cobre `ataque_forte_ticks`, `ataque_forte_alvo` e `ataque_forte_recarga_ticks`.

## Rastreabilidade

- FR-140-001..005, T001-T007, SC-140-001..003. R6: não executada (ratificada, não executável sem adaptador).

## Rollback

Reverter o commit da feature; sem migração ou estado persistido.

## Comunicação

- PR para `dev` com mídia MDMV em `docs/media/ataque-forte-canalizacao/`.
