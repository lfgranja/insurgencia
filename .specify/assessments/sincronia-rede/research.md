# Research: sincronia na rede (108)

**Pergunta decisória**: que evidência separa `go` de `kill`? Testes de rede em que 3 peers sinalizam (inicia) e em que 1 peer sinaliza duas vezes (não inicia), com observação do contador.

## Achados

- `registrar_sinalizacao_sincronia` insere no `BTreeSet` por peer; `len() >= 3` inicia e limpa. `[EV]` (sim no head).
- Nenhuma validação posicional de placas no `sim` Rust: o critério de "duas placas" do protótipo é a contagem de peers distintos (regra de produção 3). `[EV]`.
- `Mundo.sincronias_iniciadas` é público; um accessor no `ServidorRede` segue o padrão do crate. `[EV]`.
- O roteiro (106) permite enviar `sinalizar_sincronia` em ticks agendados. `[EV]`.

## Síntese

Fechável com 1 accessor e 2 testes de rede; sem mudança no `sim`. Cobertura: código no head.
