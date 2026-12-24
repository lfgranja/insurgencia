# Intake — ataque_forte: canalização 1,2 s + recarga 6 s

**Slug**: ataque-forte-canalizacao · **Data**: 2026-12-24 · **Sessão**: `INSURGENCIA - ataque forte canalizacao`
**Desvios**: rota curta (correção normativa pontual, autor único, sem fan-out): 1 eixo sequencial, define compacto, shape mínimo com ≥2 opções, decide integral.

## Fonte

- GDD §16.3/§16.4 (`docs/GDD - Insurgência.md:1504,1537`): Guerreiro — Ataque Forte com **1,2 s de canalização; 2× o dano base; 6 s de recarga** (`[HIPÓTESE]`) e "Ataque Forte aplica 2× o dano base após 1,2 s e fica indisponível por 6 s; o servidor recusa o uso durante a recarga."
- ROADMAP (nota de 2026-12-22, ressalva iii): `sim` diverge da letra de §16.4 em `atacar_forte` (0 ticks de preparo e 0 recarga).

## Escopo

Alinhar `crates/sim` ao critério do GDD sem promover número prototípico a cânone; nenhum GDD/ADR/stack/CI/contrato de rede é alterado.
