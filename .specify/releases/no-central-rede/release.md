# Release R7 — no-central-rede

**SemVer:** PATCH no changelog local (bancada de teste). O workspace permanece `0.1.0`.

**Data:** 2026-12-20

## Changelog

- `ServidorRede::resistencia_ideologica()` e `nos_estado()`: leitura somente-leitura da Ilha Central.
- Teste `conversao_de_no_apos_nivel_na_rede` (2600 ticks): após o nível 3 (tempo de partida), a Propaganda canalizada por 20 s converte o Nó 1 e reduz a Resistência de 100 para 70.

## Rastreabilidade

- FR-113-001..005, T001–T002. Revisita o defer do assess `propaganda-no-rede` (111) pelo caminho nomeado (limite do espelho resolvido no 112). R6: sem issues.

## Rollback

Reverter o commit: accessores e teste somem. Nenhum dado ou migração.
