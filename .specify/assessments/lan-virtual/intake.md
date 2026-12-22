# Intake: LAN virtualizada (127)

**Desvios:** nenhum.

## Vozes

- **Fonte (limitação)**: o cenário LAN do roteiro exige duas máquinas físicas; o nível de socket já é coberto por `dois_clientes_convergem_fora_do_loopback`.
- **Operador**: pediu prova da LAN por virtualização/sandbox enquanto não há segunda máquina.
- **Captura (código atual)**: `ServidorRede::novo_em` aceita bind em endereço arbitrário; `servidor_rede [ticks] [jogadores] [endereco]` e `cliente_rede <endereco> [ticks]` existem como exemplos; o cliente jogável tem `--servidor` e `--captura`.
- **Ambiente**: `unshare -rmn` sem privilégio funciona nesta máquina (`veth0@veth1 UP 10.213.0.1/24`, 2026-12-22); `ip netns` requer mount+user+net namespace juntos.

## Restate neutro

Não existe prova executável de que servidor e cliente conversam por um segmento de rede Ethernet (não loopback) quando só há uma máquina disponível.

## NEEDS CLARIFICATION

Nenhuma.
