# Release R7 — escambo e monopólio com tecla e HUD no cliente (145)

**SemVer:** PATCH (interface do cliente: 3 teclas de atalho para ações já existentes no `sim`; sem alteração de regras nem de protocolo).
**Data:** 2026-12-26

## Changelog

- `cliente`: teclas `6` (`Digit6`), `7` (`Digit7`) e `8` (`Digit8`) agendam respectivamente `escambo_materiais`, `escambo_suprimentos` e `monopolio_local` no ponto de coleta mais próximo, com validação no espelho local (nível, Fôlego, Ouro, recarga, alcance, ponto livre para monopólio) e preservação de monotônicos `seq`/`request_id` em recusa.
- `cliente` lib: `posicao_ponto_coleta_mais_proximo`, `atualizado_invalido_escambo`, `atualizado_invalido_monopolio` expostas como funções puras, unit-testadas (9 testes).
- Não altera `sim`, `rede`, `servidor`, `contratos` nem `metricas` (lógica de escambo/monopólio já existe nos ciclos 096/097); não altera `hash_estado` nem `ACOES_PERMITIDAS`.

## Rastreabilidade

- FR-145-001..005, T001–T08, SC-145-001..004. R6 N/A (constituição v1.2.2).

## Rollback

Reverter o commit da feature; sem migração ou estado persistido.

## Comunicação

- PR para `dev` com mídia didática MDMV; sem superfície de usuário alterada além de teclas (`N/A — sem superfície de usuário` para este PR). Após merge, reconciliação e promoção `dev → main` (Tier 4 SWE).
