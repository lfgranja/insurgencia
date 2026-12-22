# Assessment - barricada não bloqueia passagem

- **Slug**: barreira-bloqueia-passagem
- **Data**: 2026-12-22
- **Veredito**: valid (verificado em código e em teste)
- **Severidade**: high - regra canônica do GDD não aplicada
- **Paths afetados**: `crates/sim/src/lib.rs`, `crates/sim/tests/simulacao.rs`

## Comportamento observado

`ValidacaoComandos::validar` (`crates/sim/src/lib.rs`, bloco `if acao == "mover"`)
valida limite de distância, imobilização e Linha de Defesa, mas não consulta
`mundo.barreiras`. Um jogador atravessa uma barricada ativa como se ela não
existisse.

## Comportamento esperado

- GDD §10.3 (Q - Construir Barricada): "parede de 3 m de largura".
- GDD §16 (linha 1534): "a barricada bloqueia passagem por 12 s e desaparece ao
  sofrer 200 pontos de dano".

A passagem deve ser bloqueada enquanto a barricada existe.

## Comportamento preservado

- Construção, custo, duração, PV, hash e serialização da barreira não mudam.
- Quem já está dentro do raio (o construtor cria a barricada sob si) pode sair;
  ninguém de fora entra nem atravessa.
- Linha de Defesa mantém a regra atual (cruzamento de segmento).

## Reprodução

1. `Mundo::new()` + `adicionar_jogador(2)` posicionado em `(2.6, 0.0)`.
2. Inserir `Barreira { posicao: (1.0, 0.0), .. }` ativa.
3. `ValidacaoComandos::validar(&mundo, 2, "mover", 1, 1, Some((1.6, 0.0)))`
   retorna `Ok(())` (bug) em vez de `Err(CodigoRecusa::CaminhoBloqueado)`.

Comando de prova: `cargo test -p insurgencia-sim --test simulacao barreira_`.

## Evidência

- Código: `crates/sim/src/lib.rs`, bloco `if acao == "mover"` - havia limite e
  `linhas_defesa`, nenhuma menção a `barreiras`.
- GDD: linhas 574 e 1534.
- Correção e regressões: ver `fix.md` e `test.md` no mesmo diretório.
