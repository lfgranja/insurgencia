# Research: gás escalonado na rede (109)

**Pergunta decisória**: que evidência separa `go` de `kill`? Um teste de rede em que 2 peers sinalizam, a janela expira, um terceiro sinal dispara o gás e a vida dos escalonados cai.

## Achados

- `avancar_sincronias`: ao expirar a janela com sinalizadores, copia para `sinalizadores_escalonados` e arma `TICKS_MEMORIA_ESCALONADA`. `[EV]`.
- `registrar_sinalizacao_sincronia` com escalonada ativa: insere o peer, chama `aplicar_gas_lacrimogeneo` e limpa. `[EV]`.
- `aplicar_gas_lacrimogeneo` marca `gas_lacrimogeneo_ticks = 90` nos escalonados; `avancar_gas` debita 8/s e expulsa ao fim. `[EV]`.
- `Mundo.jogadores[peer].vida` é público; accessor no `ServidorRede` segue o padrão. `[EV]`.

## Síntese

Fechável com 1 accessor (`vida`) e 1 teste de rede de ~320 ticks; sem mudança no `sim`. Cobertura: código no head.
