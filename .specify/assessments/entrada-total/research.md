# Research: toda a entrada na rede (122)

**Pergunta decisória**: que evidência separa `go` de `kill`? Uma função de drenagem pura e testada que transfere os comandos locais para a fila, mais o sistema no cliente.

## Achados

- `Mundo.comandos_pendentes: VecDeque<Comando>` é a fila única de entrada local; `agendar_comando` a alimenta. `[EV]`.
- No modo conectado `avancar_simulacao` retorna cedo; nada consome a fila local, e `sincronizar_rede` substitui o mundo. `[EV]`.
- A `FilaComandos` (120) aceita `(acao, destino)` e é `Send`. `[EV]`.
- Drenar em `PostUpdate` (depois dos sistemas de entrada, antes do próximo `PreUpdate` de sincronização) preserva os comandos do frame. `[INF]` - o gate prova a compilação; a ordem é declarada.

## Síntese

Fechável com 1 função pura (`drenar_entrada`) testada na lib do cliente + 1 sistema em `PostUpdate`. Cobertura: teste determinístico da função; o efeito visual é [NV].
