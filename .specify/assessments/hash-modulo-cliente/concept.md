# Concept — opções

## Opção A (recomendada) — opção em `EspectadorCompartilhado` + flag `--hash-modulo`

- `EspectadorCompartilhado::novo_com_fila_hash(servidor, ticks_alvo, fila, hash_modulo)`; `novo`/`novo_com_fila` passam `None` (compatível).
- `com_fila` chama `cliente.definir_hash_modulo(hash_modulo)` antes do primeiro `passo`.
- `main` lê `--hash-modulo <hash>` / `--hash-modulo=<hash>` (padrão de `argumento_servidor_de`); valor vazio/ausente/iniciado por `--` é rejeitado com aviso e tratado como ausente.
- Sem a flag, comportamento atual (`hash_modulo: None`).

## Opção B — ler `--modulo DIR` e calcular hash no cliente

Exigiria carregar o manifesto/contrato no cliente (`crates/contratos` já é dependência indireta? não do cliente) e não há flag `--modulo` no cliente; escopo maior para o mesmo efeito de transmissão. Descartada.

## Opção C — variável de ambiente

Menos didática e fora do padrão de flags (`--servidor`, `--bots`, `--captura`). Descartada.
