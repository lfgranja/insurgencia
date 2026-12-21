# Converge: 119-cliente-rede

Append-only.

## 2026-12-20 — implementação

- T001–T003: dependência `insurgencia-rede`, flag `--servidor` com `ModoRede`/`EspectadorRede`, sistema `sincronizar_rede` em `PreUpdate` e gate de `avancar_simulacao`.
- Build: `cargo build -p insurgencia-cliente` OK (após corrigir import e 1 lint `needless_pass_by_value`).
- Smoke: `timeout 6 ./target/debug/insurgencia-cliente --minimizado --servidor 127.0.0.1:1` → janela criada, sem panic (exit 124 esperado).
- T004: `./verify.sh` → `ALL STAGES OK`, 406/406 testes (2 lentos).
- Desvio: 2 falhas de compilação/lint corrigidas no ciclo. O resultado visual conectado é [NV].
