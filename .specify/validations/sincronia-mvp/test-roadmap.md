# Roteiro de teste — sincronia-mvp (144)

**Escopo**: alinhar a sincronia cooperativa do MVP ao GDD §16.3/§16.4 (2 peers distintos em janela de 5 s; produção 3 preservada no Módulo base não executado), incluindo HUD/medidor e espelho solo.
**Pré-condições**: worktree `.specify/queue/worktrees/ciclo-144`, branch `feature/144-sincronia-mvp`, base `origin/dev = fa9d10e`; toolchain 1.99.1; venue de captura headless (`~/.cache/cap144`, sem janela na tela do operador).
**Superfícies**: `insurgencia-sim` (lógica/testes), `insurgencia-servidor` (rede loopback), `insurgencia-cliente` (lib/binary/HUD), capturas antes/depois, `./verify.sh`, gates Python, CI do ALVO.

## Passos

1. `cargo test --locked -p insurgencia-sim --test simulacao` — 2 sinais iniciam, repetido não inicia, espaçado inicia, 3º peer não cria 2º desafio, silenciado não sinaliza; 291+ passed.
2. `cargo test --locked -p insurgencia-servidor --test rede` — `dois_peers_distintos_iniciam_sincronia`, `terceiro_peer_nao_inicia_segunda_sincronia`, `um_unico_peer_nao_inicia_sincronia`, `entrada_pingada_aplica_gas_na_rede`.
3. `cargo test --locked -p insurgencia-cliente --lib` e `--bin insurgencia-cliente` — `linha_sincronia_hud` (`2/2`), presença/rodízio e parse existentes.
4. Capturas reais do HUD em cópia descartável headless: antes (base `fa9d10e`, 3 peers → `SINCRONIA 3/3`, 3 pips) e depois (branch 144, 2 peers → `SINCRONIA 2/2`, 2 pips), mesmo comando/parâmetros (1400×900, `CAPTURE_FRAME=120`); versionar em `docs/evidencias/ciclo-144-sincronia-mvp/` com `evidence.md`.
5. `./verify.sh` — check → clippy → nextest → fmt (`ALL STAGES OK`).
6. 6 gates Python (SDD, DAG, task-id, converge, hub-docs, assets) PASS.
7. CI do ALVO no head exato do PR (changes/gates/rust/rust-gate).

## Automatização

- Passos 1–3 e 5–6: automatizados por cargo/nextest/Python.
- Passo 4: semi-automatizado (harness descartável fora do repo; PNGs versionados + sha256 no `evidence.md`).
- Passo 7: CI remoto (observado ao vivo; `[NV]` antes).

## Rollback

Reverter o commit da feature (`SINALIZADORES_SINCRONIA`/HUD/testes) e as evidências/mídia; sem estado persistido.
