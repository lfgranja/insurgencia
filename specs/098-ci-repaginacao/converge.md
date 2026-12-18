# Converge — 098 Repaginação de CI/CD

- `changes` classifica por `scripts/ci/classificar_dominios.py` (shared⇒full, desconhecido⇒full); só `pull_request` pula o pesado.
- `rust-gate` condicional; `rust` vira agregador `if: always()` com o nome protegido; `gates` inalterado.
- Cache de cargo (registry/git) com restore em PR e save só em push; sem `target/`; `schedule` nightly.
- Baseline: p50 5,1 min/PR (40 runs verdes, 2026-12-18) registrada na spec.
- Acabamento: classificação extraída para script com self-test (18 casos) em vez de shell inline no YAML.
- Adaptação declarada: canários docs-only e vermelho plantado são pós-merge (T009) porque dependem do workflow já em `dev`; o canário shared é este próprio PR.
- R6 (`taskstoissues`) não executável neste alvo (BF-007).
- ACR: classificador lido da base (nunca do head do PR) para impedir auto-enfraquecimento; docs de plano/spec sincronizados; canários 2–3 seguem pós-merge.
