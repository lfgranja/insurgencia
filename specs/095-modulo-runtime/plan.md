# Plan — Módulos externos em runtime (095)

Assess enxuto com `Veredito: go` em
`.specify/assessments/modulo-runtime/decision.md`; desenho reverificado no
ciclo 095 sobre o trabalho herdado (validators do manifesto da spec 011,
`ErroCompatibilidade` tipado, servidor CLI com mensagens estáveis).

1. **Contratos**: `ModuloExterno` + `validar_modulo` + `conferir_modulo` em
   `crates/contratos/src/manifesto.rs` (puro, sem I/O; `serde_json::Value`
   como o restante do arquivo).
2. **Núcleo**: `ErroModulo` (`thiserror`), `carregar_modulo` com closure de
   leitura, `codigo_erro_modulo`; re-export de `ErroCompatibilidade` e
   `ModuloExterno` por `insurgencia_sim`.
3. **Servidor**: `analisar_argumentos` devolve `(ticks, Option<dir>)`;
   `carregar_modulo_externo` lê os arquivos e imprime o relatório; erros
   saem pelo `ExitCode::from(2)` já existente.
4. **Testes**: contratos (formato/campos/versão/hash/regras), núcleo (carga
   Ok, falha de leitura, hash divergente com código estável), servidor
   (`--modulo modulos/exemplo` imprime o relatório e 1 tick; diretório
   inválido e forma errada retornam exit 2 sem stdout).
5. **Evidência**: sem mudança de UI (núcleo/CLI) → declaração obrigatória de
   ausência de mudança visual no PR; mídia visual de identidade MDMV com
   diagrama do fluxo de carga.
