# Evidência de validação — 069-resiliencia-campones

**Data:** 2026-12-11 (sessão `20261211T214841Z-ciclo-069-resiliencia`)
**Âncora:** branch `feature/069-resiliencia-campones`, base `origin/dev = 40ac672`; código em `6e81fa8`.

## Tabela de passos

| # | Ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | Base 1/15 ticks | `resiliencia_base_recupera_um_a_cada_quinze_ticks` PASS (14 ticks sem cura, 15º cura e zera; gêmeo com mesmo hash) | PASS |
| 2 | Aura 1/6 e limiar 4 m | `resiliencia_junto_ao_ponto_recupera_um_a_cada_seis_ticks` PASS (3 casos: junto, exatamente 4,0 m, 4,5 m) | PASS |
| 3 | Guardas (nível 2/morto/gás/teto sem burst) | `resiliencia_nao_acumula_com_nivel_baixo_morte_ou_gas_e_sem_burst_no_teto` PASS — gás danifica (vida < 50) sem acumular | PASS |
| 4 | Durante coleta | `resiliencia_continua_durante_coleta_e_entra_no_hash` (coletando preset) PASS | PASS |
| 5 | Hash/determinismo | Isolamento do acumulador no mesmo teste do passo 4 + gêmeo no passo 1 | PASS |
| 6 | Escopo por evidência | Suíte pré-existente: **161/161** no sim já na primeira execução com base+aura (0 falhas atribuíveis) → fallback só-aura **não disparado**; escopo completo mantido | PASS |
| 7 | Gate completo | `./verify.sh` → `ALL STAGES OK`, **224 testes**, 2026-12-11 | PASS |
| 8 | Cliente/servidor (T003) | Sem mudança de código: nenhum token novo (whitelist segue 19) e a HUD já exibe `Vida:` — `cargo check`/suíte do cliente verdes dentro do `verify.sh`; visual **[NV]** | PASS lógica / **[NV]** visual |
| 9 | Gates Python | 5/5 PASS (saídas no commit de validação); converge baseline +1 entrada 069 | PASS |

## Não verificado

- CI remoto no head exato do PR (**[NV]** até observação ao vivo).
- ACR independente (etapa própria do PR).
- Captura visual da HUD (venue headless).
