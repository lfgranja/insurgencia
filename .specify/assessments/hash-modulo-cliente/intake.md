# Intake — cliente conectado apresenta hash de Módulo (`--hash-modulo`)

**Slug**: hash-modulo-cliente · **Data**: 2026-12-24 · **Sessão**: `INSURGENCIA - hash modulo cliente`
**Desvios**: rota curta (ligação de flag já suportada pelo handshake da spec 142, autor único, sem fan-out): 1 eixo sequencial, define compacto, shape mínimo com ≥2 opções, decide integral.

## Fonte

- Spec 142 (`crates/rede/src/rede.rs`): `ClienteRede::definir_hash_modulo(Option<String>)` + `ServidorRede::exigir_hash_modulo` já implementados.
- `crates/rede/src/espectador.rs`: `EspectadorCompartilhado` é o wrapper do cliente Bevy e não repassa hash.
- `crates/cliente/src/main.rs`: `--servidor` existe; não há flag de hash de Módulo.
- GDD/constituição: `[HIPÓTESE]` de transporte; nenhuma regra canônica alterada.
