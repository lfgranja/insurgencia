# Research: crate de rede compartilhado (114)

**Pergunta decisória**: mover `protocolo` para `crates/rede` mantém tudo verde com mudança mínima?

## Achados

- `protocolo.rs` depende só de `std::collections::BTreeMap`, `insurgencia_sim`, `serde`, `serde_json`, `sha2` e `thiserror` - nenhuma dependência de Bevy/Lightyear. `[EV]`.
- `rede.rs` usa `crate::protocolo::{...}`; um `pub use insurgencia_rede::protocolo;` no `lib.rs` do servidor preserva os caminhos. `[EV]`.
- Os testes inline do protocolo migram com o arquivo e passam no novo crate (51/51 no total). `[EV]`.
- O workspace inclui `crates/*`; nenhum ajuste de membros. `[EV]`.

## Síntese

Extração do protocolo é a fatia mínima da fase 1, com risco baixo. A conexão cliente/servidor fica para o próximo ciclo (a fase 1 completa). Cobertura: código no head; sem números de desempenho.
