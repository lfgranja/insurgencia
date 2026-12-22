# Concept: LAN virtualizada (127)

## Opções

- **A - Duas máquinas físicas**: prova máxima, mas depende de hardware do operador.
- **B - Dois processos na mesma pilha (já existente)**: `dois_clientes_convergem_fora_do_loopback` cobre o socket, não duas pilhas.
- **C - Dois netns + veth (recomendada)**: `unshare -rmn`, `veth0@veth1`, servidor em 10.213.0.1 e cliente em 10.213.0.2; cada lado tem pilha própria e o tráfego atravessa um segmento L2 virtual.

## Recomendação

C: reproduzível por qualquer operador/agente, sem root e sem segunda máquina; a LAN física continua sendo o carimbo final do operador.
