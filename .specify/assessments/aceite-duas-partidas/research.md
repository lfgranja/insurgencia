# Research: aceite em duas partidas (124)

**Pergunta decisória**: que evidência separa `go` de `kill`? Um teste (ignorado por padrão pelo custo) que repete a vitória duas vezes e observa vitória em ambas com um cliente modificado na segunda.

## Achados

- A rota da vitória existe e foi provada (#246): 4000 ticks por partida. `[EV]`.
- `ClienteRede::novo_com_acao_forjada` forja uma ação real (103) e o servidor a recusa. `[EV]`.
- Duas partidas = ~270 s; o gate padrão não deve pagar isso: `#[ignore]` com comando documentado é o padrão de aceite manual. `[EV]` (convenção de testes ignorados).
- O `rust-gate` roda a suíte padrão; testes ignorados não entram. `[EV]`.

## Síntese

Fechável com 1 helper de rota e 1 teste ignorado. Cobertura: código no head; a execução é registrada com `--run-ignored only`.
