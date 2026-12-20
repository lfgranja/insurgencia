> **Superado pela decision de 2026-12-20**: o diagnóstico mostrou o gate de nível (`propaganda_no` exige nível >= 3); ver `decision.md`.

# Research: propaganda no Nó pela rede (111)

**Pergunta decisória**: que evidência separa `go` de `kill`? Um teste de rede em que o jogador vai ao ponto do Nó, canaliza e o servidor registra o Nó convertido e a Resistência reduzida.

## Achados

- `aplicar_propaganda_no`: exige destino igual à posição do Nó **e** o jogador exatamente nesse ponto; marca `no_alvo`/`AcaoNo::Propaganda` e a canalização avança automaticamente (`avancar_propagandas_no_automaticas`). `[EV]`.
- `TICKS_PROPAGANDA_NO = 600` (20 s); `TEMPO` total do teste precisa cobrir ~620 ticks após o início. `[EV]`.
- O Nó 1 fica em (0.5, 0) e o spawn em (0, 0): 1 mover de 0,5 m basta (limite 1,0 m). `[EV]`.
- `Mundo.resistencia_ideologica` e `nos` são públicos; accessor no `ServidorRede` segue o padrão. `[EV]`.

## Síntese

Fechável com 1 accessor e 1 teste de ~700 ticks. Riscos: lag do espelho em partida longa (registrado no 110) e a canalização exigir permanência exata. Cobertura: código no head.
