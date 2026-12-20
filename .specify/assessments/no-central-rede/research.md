# Research: conversão de Nó na rede (113)

**Pergunta decisória**: com o limite do espelho corrigido, uma partida longa converte o Nó 1 e reduz a Resistência?

## Achados

- `nivel_minimo_para_acao("propaganda_no") = 3`; nível sobe a cada 900 ticks a partir de 900 (`avancar_niveis`); nível 3 em ~1800 ticks. `[EV]`.
- `TICKS_PROPAGANDA_NO = 600`; canalização automática enquanto o jogador permanece no ponto exato do Nó. `[EV]`.
- `Mundo.resistencia_ideologica`/`nos` públicos; accessor no `ServidorRede` segue o padrão. `[EV]`.
- O `limite_passos` derivado (112) cobre partidas de milhares de ticks (`[EV]` no teste de 1400/1300).
- Risco: ~2500 ticks ≈ 85 s por execução; o CI `rust-gate` cresce, mas é a faixa agora suportada. `[INF]`.

## Síntese

Viável: rota até o Nó no início, espera até o nível 3 (~1810) e canalização. Cobertura: código no head; o teste prova.
