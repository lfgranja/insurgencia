# Converge — 063-tres-alavancas-ilha-topo (append-only)

## 2026-12-07 — implementação

- **Estado**: `Alavanca`, `DesafioAlavanca`, `Mundo.alavancas`, `Mundo.desafios_alavanca`,
  `adicionar_alavanca`, `alavanca_mais_proxima`, `avancar_desafios_alavanca`,
  `aplicar_sinalizar_alavanca` em `crates/sim/src/lib.rs`.
- **Validação**: `CodigoRecusa::AlavancaForaDeAlcance` e ramo em `ValidacaoComandos::validar`.
- **Integração**: ramo em `fase_skills`; `avancar_desafios_alavanca` antes de `fase_skills`;
  `fase_controle_ilhas` preserva ilha capturada; hash serializa alavancas e desafios.
- **Consumidor**: `POSICOES_ALAVANCAS_LOCAIS` em `semear_espelho_local`; `solicitar_sinalizar_alavanca`
  (tecla `L`) e linha `Alavancas` na HUD do cliente.

## 2026-12-07 — correções reais durante a verificação

1. **Bug de captura**: o primeiro corte avançava `progresso` mas não marcava `desafio.capturada`,
   então a ilha nunca era capturada. Corrigido em `aplicar_sinalizar_alavanca`; o teste
   `sequencia_correta_captura_a_ilha` reproduziu o defeito antes da correção.
2. **Contrato de teste**: `desbloqueio_q_w_e_r` validava `sinalizar_alavanca` sem alavanca ao alcance e
   passou a receber `AlavancaForaDeAlcance`. Corrigido semeando três alavancas na posição do jogador —
   a asserção de aceite permaneceu, sem relaxamento.
3. **Cache local corrompido**: a compilação do cliente falhava em `cc-1.11.3` por arquivos ausentes na
   extração do registry (`apple.rs`, `generated/`, `llvm.rs`, `parser/`). Reextração do cache resolveu;
   `Cargo.lock` e `Cargo.toml` não foram tocados.

## 2026-12-07 — verificação

- `cargo test -p insurgencia-sim --test simulacao` → 127 passaram.
- `cargo clippy --locked -p insurgencia-sim -p insurgencia-cliente --all-targets -- -D warnings` → limpo.
- `cargo fmt --all` → aplicado; `--check` pendente no fechamento.
- `cargo check --locked -p insurgencia-cliente --all-targets` → OK.
