# Converge: 103-aceite-captura-forjada

Append-only. Entradas em ordem cronológica; nunca renumerar, apagar ou reordenar.

## 2026-12-20 — implementação

- T001/T002: `ClienteRede` com forja parametrizável (`forjado: Option<(String, Option<(f64, f64)>)>`; `novo(..., forjado: bool)` mantém `nao_existe`); `ServidorRede::ilhas_capturadas()` adicionado.
- T003: teste `captura_forjada_recusada_e_ilha_neutra` em `crates/servidor/tests/rede.rs`.
- T004: `cargo nextest run -p insurgencia-servidor --test rede` → 12 testes, 12 passaram, 0 pulados (inclui o novo, 2,323 s).
- Desvio: nenhum. FR-103-001..005 cobertos.
