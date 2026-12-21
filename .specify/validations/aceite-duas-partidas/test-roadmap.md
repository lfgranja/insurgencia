# Test roadmap — aceite-duas-partidas (124)

- **Escopo**: duas partidas consecutivas de vitória, a segunda com cliente modificado (GDD §16.6).
- **Pré-condições**: worktree sobre `origin/dev`; toolchain 1.99.1; ~5 min de máquina.
- **Passos**:
  1. `cargo nextest run -p insurgencia-servidor -E 'test(aceite_duas_partidas)' --run-ignored only` → PASS (~278 s).
  2. `./verify.sh` → `ALL STAGES OK` (o ignorado fica fora).
  3. 6 gates Python (CI `gates`).
- **Superfícies**: `crates/servidor/tests/rede.rs`, artefatos SDD.
- **Automatização**: execução manual documentada; fora do gate padrão por custo.
- **Rollback**: reverter os commits do ciclo.
