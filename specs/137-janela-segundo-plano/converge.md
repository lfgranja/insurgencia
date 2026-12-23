# Converge (137) - append-only

- FR-137-001 → `crates/cliente/src/lib.rs` (`ConfiguracaoJanela`, `configuracao_janela`) + teste `janela_so_abre_focada_com_primeiro_plano_explicito`.
- FR-137-002 → `crates/cliente/src/main.rs` (`plugin_janela` com `focused`/`window_level`; startup `set_minimized`).
- FR-137-003 → `--primeiro-plano` é o único argumento que liga `focada`; regra no `AGENTS.md`.
- FR-137-004 → captura real executada no modo padrão (ver `docs/evidencias/ciclo-137-janela/evidence.md`).
- FR-137-005 → diff sem `crates/sim`, `crates/rede` ou `Cargo.toml`.
- T001–T006 cobertas; nada removido.
