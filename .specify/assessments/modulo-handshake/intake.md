# Intake — hash de Módulo no handshake UDP

**Slug**: modulo-handshake · **Data**: 2026-12-24 · **Sessão**: `INSURGENCIA - modulo handshake`
**Desvios**: rota curta (correção de handshake da fatia de rede, autor único, sem fan-out): 1 eixo sequencial, define compacto, shape mínimo com ≥2 opções, decide integral.

## Fonte

- ROADMAP (nota de 2026-12-22, ressalva iii): handshake UDP sem hash de Módulo; `crates/rede/src/protocolo.rs` só trafega `Ola { versao }`.
- `crates/contratos`: todo Módulo é identificado por `content_hash` (SHA-256 do manifesto/conteúdo); `crates/sim::carregar_modulo` recusa hash divergente; o servidor CLI `--modulo DIR` já aplica o contrato.
- Nenhuma regra canônica do GDD é alterada; o hash é transporte/contrato, não regra de jogo.
