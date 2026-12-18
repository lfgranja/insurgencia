# Converge — 095-modulo-runtime (append-only)

## 2026-12-18 — 1ª entrada (Módulos externos em runtime)

- Herança: worktree `ciclo-095` de sessão anterior (sem entrada no ledger),
  assumida após confirmação de posse pelo SWE; commit original preservado.
- `contratos::manifesto`: `ModuloExterno` + `validar_modulo` (formato e
  tipos) e `conferir_modulo` (versão → hash bem formado → regras → hash),
  puros e sem I/O.
- `sim`: `ErroModulo` (`Leitura`/`Compatibilidade`), `carregar_modulo`
  (closure de leitura; SHA-256 do regras) e `codigo_erro_modulo`
  (código literal estável); re-export de `ErroCompatibilidade`/
  `ModuloExterno`.
- `servidor`: forma `--ticks N [--modulo DIR]`; carga e relatório estável
  em stderr (`modulo: <id> contrato=<v> protocolo=<p> arquivos=<n>
  hash=ok`); erros em exit 2 sem stdout.
- Testes acrescentados neste ciclo: contratos 3 (módulo válido; formato e
  campos; versão/hash/regras), sim 2 (carga Ok; leitura e hash divergente
  com código estável) e servidor 2 (`--modulo modulos/exemplo` com
  relatório e 1 tick; diretório inválido e forma errada em exit 2).
- Acabamento: clippy pedantic (`SemVer` com crases; `assert_eq!` contra
  vetor vazio em vez de `assert!(is_empty)`).
- Adaptação declarada: as regras do Módulo são validadas (contrato +
  hash) mas não executadas pelo motor neste ciclo.
- Sem mudança visível no cliente (núcleo/CLI) — declarado no PR.
- R6 (`taskstoissues`) não executável neste alvo (BF-007).
- Baseline append-only: entrada adicionada ao
  `converge-append-only-baseline.json` (+1).
