# Analyze 064 — Gás lacrimogêneo na entrada escalonada da Ilha Meio

Análise read-only do plano contra a spec, o GDD e o código no baseline `7652a4a`.

## Cobertura requisito → tarefa → teste

| Requisito | Tarefa | Teste |
|:--|:--|:--|
| FR-064-1 | T001, T002, T004 | `entrada_escalonada_aplica_gas_e_nao_inicia`, `tentativa_esquecida_nao_pune_sinal_tardio` |
| FR-064-2 | T005 | `entrada_escalonada_aplica_gas_e_nao_inicia`, `sinal_apos_janela_expirada_nao_inicia` |
| FR-064-3 | T003, T006 | `gas_causa_24_de_dano_e_expulsa_apos_tres_segundos` |
| FR-064-4 | T006 | `escudo_reduz_gas_em_15_por_cento` |
| FR-064-5 | T007 | `gas_suspende_regeneracao_de_folego` |
| FR-064-6 | T001, T006 | `gas_causa_24_de_dano_e_expulsa_apos_tres_segundos` |
| FR-064-7 | T008 | `hash_reflete_gas` |
| FR-064-8 | T009 | inspeção da HUD (compilação coberta por `cargo check --all-targets`) |

## Consistência

- Nenhum requisito sem tarefa; nenhuma tarefa sem requisito.
- O comportamento novo não altera as 16 ações nem os códigos de recusa.
- `sinal_apos_janela_expirada_nao_inicia` fixava o contrato antigo
  ("janela nova"); foi reescrito para o contrato canônico, sem afrouxar asserções
  (o teste agora verifica gás, ausência de janela e ausência de desafio).
- A memória escalonada é limpa ao completar o desafio, portanto não vaza para
  tentativas futuras.

## Riscos residuais

- Dano de gás em décimos: a conversão para PV descarta o resto na expulsão
  (4 décimos); documentado e coberto pelo teste de escudo.
