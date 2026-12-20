# Research: espectador na rede (116)

**Pergunta decisória**: que evidência separa `go` de `kill`? Um espectador conectado que compara hash por tick com o servidor e nunca envia comando.

## Achados

- `passo_cliente` decide o comando a enviar; suprimir o envio é um ramo.
- O espelho já confere `hash_estado()` contra o snapshot; `comandos_aplicados` conta comandos replicados (0 sem remetentes).
- `Mundo` do espelho é acessível pela resource `EstadoCliente`.
- `ServidorRede::novo(1, TICKS)` ticka com 1 conexão. `[EV]`.

## Síntese

Fechável com 1 flag (`sem_comandos`), 1 construtor e 1 accessor; teste de 60 ticks com 1 peer. Risco baixo. Cobertura: código no head.
