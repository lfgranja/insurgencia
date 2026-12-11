# Evidência de validação — 067-critico-ilha-meio

**Data:** 2026-12-11 (sessão `20261211T121658Z-ciclo-067-heranca`, herança da sessão órfã de 2026-12-08)
**ID do feature:** `067-critico-ilha-meio` · **Backlog:** BF-009a
**Âncora:** branch `feature/067-critico-ilha-meio-heranca` a partir do head do PR #91 `909116e`; código no commit `9d1f6f8`, docs/herança em `2581a0d`.
**Nota:** a evidência herdada da sessão anterior foi **descartada** (descrevia um sistema `Fase::Skills` inexistente no código e um commit truncado); esta tabela substitui-a com saídas reais desta sessão.

## Tabela de passos (roteiro `test-roadmap.md` reconciliado pelo `analyze.md`)

| # | Ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | Whitelist com 18 tokens e `intentar_critico_ilha_meio` sem exigir destino | `cargo test -p insurgencia-sim` (assert em `coleta_eficiente_esta_na_whitelist_e_exige_destino` atualizado 17→18) + `critico_ilha_meio_esta_na_whitelist_sem_exigir_destino` PASS | PASS |
| 2 | Recusas `AcaoBloqueada` (partida encerrada, morto, repetido) sem avançar monotônicos | `critico_sem_folego_e_partida_encerrada_sao_recusados_pelo_validador` e `critico_repetido_recusa_sem_mudar_registro_nem_monotonicos` PASS (149 testes no sim) | PASS |
| 3 | Crítico válido altera o hash, registra tick e debita 5 de Fôlego | `critico_ilha_meio_valido_altera_hash_e_registra_tick` PASS; sonda CLI `--ticks 2`: `0 ba15e290…` → `1 5af0c764…`, exit 0 | PASS |
| 4 | Fôlego insuficiente recusa sem débito | Mesmo teste do passo 2: validador devolve `FolegoInsuficiente` com `folego = CUSTO_CRITICO_FOLEGO - 1` | PASS |
| 5 | Sem efeito em winner/loot/pessoas | Teste do passo 3 afirma `resultado` none, `vida`/`materiais`/`suprimentos` inalterados; a aplicação só escreve `critico_ilha_meio` e debita fôlego | PASS |
| 6 | Determinismo (duas instâncias, mesmo hash) | `gemeo.hash_estado() == mundo.hash_estado()` no teste do passo 3; suíte CLI com hashes estáveis | PASS |
| 7 | Suíte completa | `./verify.sh` → `ALL STAGES OK`, **207 testes** (check → clippy `-D warnings` → nextest → fmt `--check`), 2026-12-11 na worktree própria | PASS |
| 8 | Cliente reflete o estado (tecla `N`, linha de HUD) | `cargo check -p insurgencia-cliente --all-targets` OK e `cargo test -p insurgencia-cliente --lib` verde dentro do `verify.sh`; captura visual **[NV]** (venue headless, sem display automatizável) | PASS parcial (lógica) / **[NV]** visual |
| 9 | Gates Python locais | `sdd-completeness PASS (spec_dirs=66 gaps=0 baselined=0)`, `work-order-dag PASS (66 files, 679 tasks, 341 edges, 0 cycles)`, `task-id-uniqueness PASS (0 duplicates)`, `converge-append-only PASS (files=45 baselined=45)`, `hub-docs-gate PASS (0 errors, 0 warnings)` — todos exit 0, 2026-12-11 | PASS |

## Sondas CLI coladas

```text
$ printf '7 intentar_critico_ilha_meio 1 1\n' | cargo run -p insurgencia-servidor -- --ticks 2
0	ba15e2907827ff9745351fa8050e66c44bb59bd36848b32c0e496eeb4bba9581
1	5af0c764f19f0cbfcffa51f0ba3b5c8490e5d12ac34df69f9c7c0923efbc2cad
exit=0

$ printf '7 intentar_critico_ilha_meio 1 1 0.0 0.0\n' | cargo run -p insurgencia-servidor -- --ticks 1
linha 1: ação não aceita coordenadas
exit=2
```

## Não verificado

- CI remoto no head exato do PR (**[NV]** até observação ao vivo).
- ACR independente do PR (etapa própria, Anexo B/§6).
- Captura visual da HUD no cliente (venue headless; build/lógica verdes).
