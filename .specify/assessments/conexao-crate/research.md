# Research: conexão no crate compartilhado (115)

**Pergunta decisória**: mover `rede.rs` para `insurgencia-rede` mantém o gate verde com mudança mecânica?

## Achados

- `rede.rs` usa `bevy`, `lightyear`, `sim`, `thiserror` (ErroRede) e `crate::protocolo`; nada específico do `servidor`. `[EV]`.
- `servidor/src/main.rs` usa só std + `sim`; testes/exemplos usam `insurgencia_servidor::rede` (reexportável). `[EV]`.
- Após o move, o `servidor` não usa bevy/lightyear/serde/sha2/thiserror (0 ocorrências em src/tests/examples). `[EV]` (grep).
- 51/51 testes passam com o `servidor` reduzido a `sim` + `rede`. `[EV]`.

## Síntese

Move mecânico com poda de dependências; risco baixo. Cobertura: suíte executada no head.
