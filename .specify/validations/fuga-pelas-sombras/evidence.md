# Evidência de validação — 068-fuga-pelas-sombras

**Data:** 2026-12-11 (sessão `20261211T211151Z-ciclo-068-fuga-sombras`)
**Âncora:** branch `feature/068-fuga-pelas-sombras`, base `origin/dev = 08c4cc6`; código em `34bb1ea`.

## Tabela de passos

| # | Ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | Whitelist 19 tokens, fuga sem destino | `coleta_eficiente_esta_na_whitelist_e_exige_destino` (18→19) + `fuga_recusas_…` afirma token/exceção | PASS |
| 2 | Válida base 90/decaimento | `fuga_valida_aplica_90_debita_recarga_e_decai_um_por_tick` PASS | PASS |
| 3 | Bônus junto a barricada = 150 | `fuga_junto_a_barricada_aplica_150` PASS | PASS |
| 4 | Recusas tipadas (validador + tick) | `fuga_recusas_tipadas_sem_debito_nem_monotonicos` PASS (FolegoInsuficiente/FugaEmRecarga/AcaoBloqueada × silenciado, nível 1, encerrada) | PASS |
| 5 | Quebra por ataque/outra ação; `mover` não quebra | `fuga_quebra_ao_atacar_e_a_outra_acao_mas_nao_ao_mover` PASS (inclui ramo void `atacar_forte` com dano aplicado) | PASS |
| 6 | Determinismo (duas instâncias) | Asserts de hash gêmeo no teste do passo 2 | PASS |
| 7 | Gate completo | `./verify.sh` → `ALL STAGES OK`, **216 testes**, 2026-12-11 (check → clippy `-D warnings` → nextest → fmt `--check`) | PASS |
| 8 | CLI deriva recusas do núcleo | `7 fuga_pelas_sombras 1 1` → `linha 1: acao bloqueada por nivel`, exit 2; com coordenadas → `linha 1: ação não aceita coordenadas`, exit 2 (teste `fuga_pelas_sombras_e_recusada_por_nivel_no_cli_e_rejeita_destino` PASS) | PASS |
| 9 | Cliente (tecla `I`, HUD) | `cargo check -p insurgencia-cliente --all-targets` e lib 11 testes verdes dentro do `verify.sh`; visual **[NV]** | Parcial / **[NV]** visual |
| 10 | Gates Python | 5/5 PASS (saídas no commit de validação); converge com baseline regenerado (+1 entrada 068) | PASS |

## Sondas CLI coladas

```text
$ printf '7 fuga_pelas_sombras 1 1\n' | cargo run -p insurgencia-servidor -- --ticks 1
linha 1: acao bloqueada por nivel
exit=2

$ printf '7 fuga_pelas_sombras 1 1 0.0 0.0\n' | cargo run -p insurgencia-servidor -- --ticks 1
linha 1: ação não aceita coordenadas
exit=2
```

## Não verificado

- CI remoto no head exato do PR (**[NV]** até observação ao vivo).
- ACR independente (etapa própria do PR).
- Captura visual da HUD (venue headless).
