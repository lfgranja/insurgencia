# Fix - barricada bloqueia passagem

- **Slug**: barreira-bloqueia-passagem
- **Data**: 2026-12-22
- **Status**: applied

## Mudança

Em `crates/sim/src/lib.rs`:

1. Nova constante `LARGURA_BARREIRA_M: f64 = 3.0` (GDD §10.3/§16), documentada
   como `[HIPÓTESE]` de protótipo: a barreira é um ponto com PV, sem orientação
   de parede, então o bloqueio usa raio de meia largura (1,5 m).
2. No bloco `if acao == "mover"` de `ValidacaoComandos::validar`, após a Linha
   de Defesa: recusa com `CodigoRecusa::CaminhoBloqueado` quando o segmento
   origem→destino passa a até `LARGURA_BARREIRA_M / 2.0` de uma barreira ativa.

## Regra de saída

Se a origem já está dentro do raio, o movimento é permitido (o construtor cria
a barricada sob si e não fica preso). Fora isso, entrar, cruzar ou raspar a
borda é recusado; a distância é medida ao segmento, não só aos extremos.

## Arquivos

- `crates/sim/src/lib.rs` (+~24 linhas)
- `crates/sim/tests/simulacao.rs` (+~50 linhas, 2 testes)

## O que não muda

- Nenhum estado novo: `hash_estado()` e a serialização da barreira ficam iguais.
- Custo, canalização, PV, duração e limite de barreiras por jogador ficam iguais.
- `CaminhoBloqueado` é o mesmo código já usado pela Linha de Defesa.
