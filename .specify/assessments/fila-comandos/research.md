# Research: fila de comandos (120)

**Pergunta decisória**: que evidência separa `go` de `kill`? Teste em que a fila compartilhada entrega um comando distinto (ex.: mover para um ponto fora da oscilação padrão) e o servidor o aplica.

## Achados

- `EstadoCliente` roda dentro da thread; `Arc<Mutex<VecDeque<...>>>` cruza com segurança (`App` não cruza). `[EV]`.
- O `passo_cliente` já decide um comando por frame; a fila entra como prioridade entre roteiro e mover padrão. `[EV]`.
- `ResultadoCliente.posicao_final` discrimina a fila do mover padrão (que oscila em x). `[EV]`.

## Síntese

Fechável com 1 struct, 1 campo, 1 construtor e 1 teste. Cobertura: código no head.
