# Release (R7) — 064 gás lacrimogêneo na entrada escalonada

**Estado: aprovado para promoção.** R4 aprovado em
`.specify/validations/gas-lacrimogeneo-ilha-meio/validate.md`; a promoção final
(`dev → main`) e o deploy são competência do SWE.

## Versão proposta

`0.1.0-local` (protótipo; sem tag, sem deploy por agente).

## Changelog

- Adiciona detecção de **entrada escalonada** na sincronia da Ilha Meio: uma
  tentativa que expira com 1–2 peers fica memorizada por 150 ticks (5 s) e o
  próximo sinal recebe gás lacrimogêneo em vez de abrir janela nova
  (GDD §7:311, §16.4). Uma tentativa esquecida sem sinal retardatário não pune
  ninguém.
- Adiciona dano contínuo de gás: 80 décimos por segundo (8 pontos) por 3 s,
  total de 24, reduzido a 20 (68 décimos/s) com escudo ativo, ativando
  `RESISTENCIA_CONTINUA_ESCUDO_PERCENT` (GDD §10.6:691) e suspendendo a
  regeneração de Fôlego (GDD §10.5:664) enquanto durar o efeito.
- Adiciona expulsão determinística para `POSICAO_EXPULSAO_SINCRONIA` e os sinais
  `gas_lacrimogeneo:<tick>` e `expulsao:<peer>:<tick>`.
- Inclui gás e memória escalonada no `hash_estado` (hash canônico ampliado).
- Exibe `Gás lacrimogêneo: <ticks>` na HUD do cliente.
- Requisitos: FR-064-1..8; tarefas T001..T012; sem issues externas associadas.

## Rollback

Reverter o commit da feature em `dev` restaura o contrato anterior (sinal tardio
abre janela nova, sem gás). Nenhum dado persistido, migração ou configuração de
infraestrutura é afetado.

## Pendências após a aprovação

1. ~~Executar `./verify.sh` e os cinco gates Python.~~ concluído.
2. ~~Abrir o PR, executar o roteiro e obter ACR independente.~~ em andamento.
3. Mesclar em `dev` e abrir `dev → main`; escalonar ao SWE.
