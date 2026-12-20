# Concept: conexão no crate compartilhado (115)

## Opções

- **A (recomendada)**: `git mv` de `rede.rs` para `insurgencia-rede`, reexport no `servidor`, poda de dependências órfãs.
- **B**: dividir `rede.rs` em módulos (`conexao` compartilhada + cliente de teste no servidor); mais fino, mais trabalho e risco.
- **C**: não fazer.

## Recomendação

A agora: menor risco e prova o move; a divisão fina pode vir quando o cliente jogável precisar de uma API diferente do cliente de teste.
