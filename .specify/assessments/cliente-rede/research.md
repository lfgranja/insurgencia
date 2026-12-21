# Research: cliente conecta ao servidor (119)

**Pergunta decisória**: que evidência separa `go` de `kill`? O cliente compilar e rodar em modo conectado lendo o espelho, com o gate verde; o resultado visual é [NV] sem venue de captura nesta sessão.

## Achados

- `avancar_simulacao` é o único avanço local do mundo; gate por recurso desliga-o. `[EV]`.
- `EspectadorCompartilhado` publica o espelho sob Mutex; um sistema em `PreUpdate` pode substituir `Simulacao(Mundo)` quando o tick avança. `[EV]`.
- A entrada local enfileira comandos no mundo local; com o mundo substituído a cada frame, ela não afeta o espelho (desabilitada de fato). `[EV]`.
- Venue de captura visual do cliente: [NV] nesta sessão (sem captura); o AGENTS.md exige `--minimizado` para agentes.
- `ModoRede` como recurso default mantém o comportamento solo idêntico.

## Síntese

Fatiável: flag + recurso + sistema de sincronização + gate. A prova visual fica [NV] documentada.
