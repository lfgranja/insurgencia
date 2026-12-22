# Implementation Plan (127)

## Abordagem

Dois namespaces de rede (`lan-b` no lado do cliente) ligados por `veth0@veth1`, dentro de `unshare -rmn` (user+mount+net), servidor em 10.213.0.1 e cliente em 10.213.0.2.

## Arquivos

- `scripts/aceite/lan_virtual.sh`: monta o venue, roda os exemplos, propaga o código de saída.
- `docs/ROTEIRO-TESTE-REDE.md`: cenário 3b (LAN virtual) distinto do 3 (LAN física).
- Evidência em `docs/evidencias/ciclo-127-lan/`.

## Gate

`./verify.sh` no CI do ALVO; script de aceite é manual (namespaces variam por ambiente).

## Riscos

- `ip netns` exige mount ns; sem ele o script falha com mensagem.
- O veth é L2 virtual, não uma NIC física: não substitui a LAN física.
