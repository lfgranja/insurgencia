# Research: ponto de coleta forjado (105)

**Pergunta decisória**: que evidência separa `go` de `kill`? Um teste de integração onde a coleta forjada é recusada e os Materiais permanecem zero após tempo suficiente para um crédito legítimo.

## Achados

- `ValidacaoComandos::validar` para `coletar_ponto`: exige destino e `dentro_do_alcance(posicao, ponto, 1.0)`; senão `DestinoInvalido` ("destino ausente ou fora do ponto"); ponto esgotado/em recarga → `PontoDeColetaEsgotado`. `[EV]` (`crates/sim/src/lib.rs` no head).
- O crédito ocorre a cada `TICKS_CICLO_PONTO` (3 s = 90 ticks) durante a coleta; com 120 ticks (4 s) o ciclo de crédito de 3 s é coberto, mas a aplicação recheca distância e ignoraria em silêncio; o discriminante é a recusa exata. `[EV]` (constante de ciclo citada no GDD §16.4: 3 s).
- `Jogador.materiais` começa em 0 e é público no `Mundo`. `[EV]`.
- `ServidorRede` já expõe leituras do mundo (`ilhas_capturadas`, `progresso_alavancas`); o padrão de accessor é estabelecido. `[EV]`.

## Síntese

Fechável com um accessor e um teste; 120 ticks tornam a asserção de Materiais não vazia. Cobertura: código no head; sem números de desempenho.
