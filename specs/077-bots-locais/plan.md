# Plan — Bots locais determinísticos (077)

Assess enxuto com `go` em `.specify/assessments/bots-locais/decision.md`
(sequência C do assess `rede-real`; NC-3 não invocada — zero rede).

1. **Lib (policy)**: `comandos_bots(mundo, bots)` puro em
   `crates/cliente/src/lib.rs` — para cada peer (slice ordenado e sem
   duplicatas internamente), se `posicao` ∈ `POSICOES_NOS_LOCAIS` (igualdade exata de
   campo, como o `sim`), `nivel >= 3` e `no_alvo.is_none()`, pré-valida com
   `ValidacaoComandos::validar` (`seq+1`/`request_id+1` do próprio
   `Jogador`) e emite 1 `propaganda_no`. Sem estado paralelo: `no_alvo`
   **é** o registro de “já agiu”. Testes unitários das 4 fronteiras.
2. **Lib (rótulo)**: campo `bots` em `DadosHud`; `texto_hud` insere
   `Bots locais: {n} (espelho, sem rede)` só quando `n > 0`.
3. **Binário**: flag `--bots` em `main`; recurso `ModoBots(bool)`;
   semeadura 4..=10 no `configurar` (líderes nas posições exatas dos Nós
   via `POSICOES_NOS_LOCAIS`; demais em grade fixa); system `executar_bots`
   registrado **antes** de `avancar_simulacao` na segunda cadeia `Update`;
   `atualizar_texto` preenche `bots = 7` só com a flag.
4. **Harness**: teste na lib com `Mundo` + `semear_espelho_local` + peers
   1..=10 nas mesmas posições da flag; loop de 1 decisão/tick até
   `Vitoria` (esperado ≈1800 ticks de nível + 600 de propagação + pulso);
   assert de hash idêntico na 2ª execução. GUI (1 decisão/frame, até 4
   ticks/frame) é espelho, não oráculo — declarado na spec.
5. **Prova**: capturas headless sem janela (render target, cópia
   descartável do ciclo 075) 1280×720 sem-bots × com-bots em
   `docs/evidencias/ciclo-077-bots/`; `./verify.sh` + 5 gates Python.
6. **Docs**: roadmap/evidence/validate/release/converge + baseline;
   STATE 077. R6 não executável (BF-007).
