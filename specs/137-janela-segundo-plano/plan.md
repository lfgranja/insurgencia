# Plan (137)

**Base**: `origin/dev` `1085949` · **Worktree**: `.specify/queue/worktrees/janela-segundo-plano-137`

## Abordagem

1. Helper puro na lib: `ConfiguracaoJanela` + `configuracao_janela(args)` (foco = `--primeiro-plano` e sem `--minimizado`), com teste inline.
2. `main.rs`: `plugin_janela(janela)` configura `Window { focused, window_level }`; `ModoJanela(ConfiguracaoJanela)`; startup minimiza quando preciso e imprime `JANELA minimizada=… focada=…`.
3. `AGENTS.md`: regra explícita (segundo plano por padrão; `--primeiro-plano` só por ordem do SWE).
4. Evidência: teste da lib, execução real com captura, `./verify.sh`.

## Arquivos

- `crates/cliente/src/lib.rs` (+44)
- `crates/cliente/src/main.rs` (+~55/-~15)
- `AGENTS.md`, `specs/137-janela-segundo-plano/`, `.specify/assessments/janela-segundo-plano/`, `.specify/{validations,releases}/janela-segundo-plano/`, `docs/evidencias/ciclo-137-janela/`, `docs/media/ciclo-137-janela/`

## Riscos

- `focused=false` não suportado em X11/Wayland pelo winit: mitigado por minimizar + `AlwaysOnBottom`; residual `[NV]`.
- `AlwaysOnBottom` não suportado em Wayland: ignorado sem erro.

## Rollback

Reverter o commit; nenhum estado persistido ou contrato muda.
