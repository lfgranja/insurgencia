# Research: dois jogadores na rede (123)

**Pergunta decisória**: que evidência separa `go` de `kill`? Um teste em que dois clientes seguem rotas diferentes e cada espelho termina na posição da própria rota, com convergência.

## Achados

- O cliente de teste aceita roteiro por instância (106); cada cliente tem o próprio `seq`/espelho. `[EV]`.
- O servidor atribui `peer_id` por conexão e valida por peer. `[EV]`.
- Posições finais distintas (0.5,0) e (0,0.5) discriminam interferência (se um comando fosse aplicado ao peer errado, as posições trocariam). `[EV]`.
- `ResultadoCliente.posicao_final` expõe a posição do próprio jogador em cada espelho. `[EV]`.

## Síntese

Teste de ~60 ticks, sem mudança de produção. Cobertura: código no head; o teste prova.
