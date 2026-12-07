# Evidência — 064 gás lacrimogêneo na entrada escalonada

Worktree `.specify/queue/worktrees/cycle-064`, branch
`feature/064-gas-lacrimogeneo-ilha-meio`, base `7652a4a`. Data: 2026-12-07.

Roteiro: `.specify/validations/gas-lacrimogeneo-ilha-meio/test-roadmap.md`.
Superfície real do ALVO: núcleo determinístico, CLI headless e HUD Bevy. Não há
UI web; a máquina não tem display, então a inspeção visual da HUD não é
possível e está declarada como limitação.

| Passo | Comando / ação | Saída observada | Resultado | Captura |
|--:|:--|:--|:--:|:--|
| 1 | `cargo check --locked --workspace --all-targets` | `Finished dev profile [unoptimized] target(s) in 0.46s` | PASS | terminal |
| 2 | `cargo test -p insurgencia-sim --test simulacao` | `test result: ok. 133 passed; 0 failed; 0 ignored` | PASS | terminal |
| 3 | `cargo test -p insurgencia-servidor --test cli` | `test result: ok. 12 passed; 0 failed; 0 ignored` | PASS | terminal |
| 4 | `cargo test -p insurgencia-cliente --lib` | `test result: ok. 10 passed; 0 failed; 0 ignored` | PASS | terminal |
| 5 | `cargo clippy --workspace --all-targets --all-features -- -D warnings` | `Finished dev profile ... in 5.61s` (exit 0) | PASS | terminal |
| 6 | `cargo fmt --all -- --check` | exit 0 | PASS | terminal |
| 7 | `./verify.sh` | `verify.sh: stage 4 ok (0s)` · `verify.sh: ALL STAGES OK` · `189 tests run: 189 passed, 0 skipped` | PASS | terminal |
| 8 | Cinco gates Python (`check_sdd_completeness`, `check_work_order_dag`, `check_task_id_uniqueness`, `check_converge_append_only`, `hub_docs_gate`) | `PASS (spec_dirs=63 gaps=0)` · `PASS (files=63 tasks=662 edges=341 cycles=0)` · `PASS (tasks_files=63 duplicates=0)` · `PASS (files=44 baselined=44)` · `PASS (0 errors, 0 warnings)` | PASS | terminal |
| 9 | Sonda CLI ponta a ponta: `printf '1 sinalizar_sincronia 1 1\n2 sinalizar_sincronia 1 2\n3 sinalizar_sincronia 1 3\n' \| ./target/debug/insurgencia-servidor --ticks 2` | `0\t0233a44b0d3dd4bce6a4e0673f3b368f1177d834dfe48dac0bec19757383a885` e `1\tc2bda7770c5d551d1f17fc65178f1a3e44d4e1740f6b02be2a85380001e51fb8`, exit 0 | PASS | terminal |
| 10 | HUD do cliente (leitura de código + `cargo check --all-targets`) | `crates/cliente/src/main.rs:1449,1491,1582,1609` — campo `gas_lacrimogeneo_ticks` e linha `Gás lacrimogêneo: {gas} ticks`; compila sem avisos | PARCIAL | inspeção |

## Escopo coberto pelos testes do passo 2

Os 133 testes de `simulacao.rs` incluem os seis do ciclo:

- `entrada_escalonada_aplica_gas_e_nao_inicia` — entrada desalinhada não abre
  janela e aplica gás.
- `gas_causa_24_de_dano_e_expulsa_apos_tres_segundos` — 90 ticks de gás geram
  24 de dano (80 décimos/s) e expulsão para `POSICAO_EXPULSAO_SINCRONIA`.
- `escudo_reduz_gas_em_15_por_cento` — 24 → 20 de dano com escudo ativo.
- `gas_suspende_regeneracao_de_folego` — `regenerar_folego` não age enquanto
  `gas_lacrimogeneo_ticks > 0`.
- `tentativa_esquecida_nao_pune_sinal_tardio` — memória de 150 ticks de uma
  tentativa incompleta não pune um sinal tardio legítimo.
- `hash_reflete_gas` — o hash canônico muda quando o gás entra no estado.

## Limitações declaradas

- Sem display: a linha `Gás lacrimogêneo: <ticks>` foi verificada por inspeção
  de código e compilação, não visualmente. Captura de tela dispensada por
  ausência de display (justificativa exigida pela seção 0.3), não por escolha.
- A sonda CLI do passo 9 exercita o caminho de sincronia válida ponta a ponta;
  o caminho temporal do gás (janela expirando entre tentativas) não é
  reproduzível pela CLI, que agenda todo o stdin no tick 0 — por isso ele é
  coberto pelos testes determinísticos do passo 2.
- Nenhum status remoto foi observado nesta janela; qualquer afirmação sobre CI,
  PR ou merge é `[NV]` até ser colada ao vivo.
