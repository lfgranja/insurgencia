# Research: espectador compartilhado (118)

**Pergunta decisória**: que evidência separa `go` de `kill`? Um teste em que uma thread espelha o servidor e o espelho é lido de fora.

## Achados

- `ClienteRede` contém `App` Bevy: `!Send`; o construtor precisa rodar dentro da thread (padrão dos testes existentes). `[EV]`.
- `Mundo` não deriva `Clone`, mas todos os campos já são `Clone`: adicionar o derive compila sem cascata. `[EV]`.
- `ErroRede::EnderecoAusente` existe para propagar falha de bind via canal. `[EV]`.
- O espelho pode ser lido sob `Mutex` com clone consistente; custo por frame é uma limitação conhecida. `[EV]`.

## Síntese

Viável e verificável em loopback. Cobertura: código no head.
