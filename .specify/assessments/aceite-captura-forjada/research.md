# Research: aceite de captura forjada (103)

**Pergunta decisória**: que evidência separa `go` de `kill/defer`? Um teste de integração capaz de forjar uma ação real de captura e observar recusa + neutralidade da ilha.

## Achados

- `crates/sim/src/lib.rs`: `CodigoRecusa::AlavancaForaDeAlcance` ("alavanca fora de alcance") existe e é emitida por `ValidacaoComandos::validar`; `aplicar_sinalizar_alavanca` exige alavanca próxima. `[EV]` (grep no head `15d2719`).
- `crates/servidor/src/rede.rs`: o servidor valida na fronteira antes de agendar e responde `MensagemServidor::Recusa { codigo }`; o cliente de teste guarda `recusas` e `forjados_replicados`. `[EV]`.
- `crates/servidor/tests/rede.rs`: a forja atual é fixa em `nao_existe`; o teste de duas partidas declara o §16.4 completo fora da fatia. `[EV]`.
- `Mundo.desafios_alavanca: BTreeMap<u64, DesafioAlavanca>` com `capturada: bool` públicos. `[EV]`.

## Síntese

O critério é fechável com mudanças pequenas no crate `servidor` (bancada de teste e leitura), sem tocar o `sim` nem inventar regras. Cobertura: evidência de código no head; sem números de desempenho.
