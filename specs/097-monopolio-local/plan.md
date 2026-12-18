# Plan — 097 Monopólio Local

**Base**: `origin/dev` `6b15e03` · **Branch**: `feature/097-monopolio-local`

## Superfície de código

- `crates/sim/src/lib.rs` (único crate tocado):
  - Constantes: `CUSTO_MONOPOLIO_OURO=30`, `CUSTO_MONOPOLIO_FOLEGO=30`, `ALCANCE_MONOPOLIO_M=10.0`, `DURACAO_MONOPOLIO_TICKS=240`, `RECARGA_MONOPOLIO_TICKS=540`, `OURO_MONOPOLIO_POR_SEGUNDO=5`.
  - `ACOES_PERMITIDAS`: `monopolio_local` (31ª ação); `nivel_minimo_para_acao`: nível 3; `acao_bloqueada_por_silencio`: sim.
  - `PontoDeColeta`: `monopolio_ticks: i64`, `monopolio_dono: Option<u64>`.
  - `Jogador`: `monopolio_recarga_ticks: i64` (decrementada em `avancar_ferramentas_agricolas`, no padrão das recargas).
  - `CodigoRecusa`: `MonopolioEmRecarga`, `MonopolioAtivo` (+ `Display` estável).
  - `fase_skills`: dispatch `monopolio_local` → `aplicar_monopolio` (1 por jogador/tick).
  - `avancar_monopolios`: decrementa, credita 5 Ouro a cada 30 ticks, libera ao fim; chamado na sequência temporizada de `avancar_tick` (após `avancar_pontos_coleta`).
  - `aplicar_coleta_ponto`/`avancar_pontos_coleta`: com monopólio ativo, só `monopolio_dono` inicia/mantém ciclo.
  - `hash_estado`: campos novos em `serializar_pontos_coleta`, na string do jogador e Ouro já coberto.
- `crates/sim/tests/simulacao.rs`: testes de integração (só API pública).

## Fora de mudança

- `servidor`: herda a lista e a exigência de destino (sem alteração).
- `cliente`: sem tecla/HUD neste ciclo (declarado no PR).
- Hash de ações: nenhum campo de jogador além da recarga é adicionado.

## Testes (T-)

1. Ativação: custos debitados, recarga 540, ponto marcado.
2. Renda: +5 Ouro a cada 30 ticks; total +40 em 240 ticks; libera ao fim.
3. Recusas: sem Ouro, sem Fôlego, fora de alcance, ponto inexistente, recarga ativa, ponto já monopolizado (códigos exatos).
4. Coleta restrita: dono coleta; segundo jogador não inicia ciclo.
5. Hash: recarga do jogador e estado do ponto mudam o hash.
6. Uma ativação por jogador por tick.

## Riscos

- Ordem de fase: `avancar_monopolios` entra depois de `avancar_pontos_coleta`; a ordem é determinística e coberta por teste.
- Renda no tick de expiração: crédito condicionado a `monopolio_ticks % 30 == 0` antes do decremento final; teste de borda nos 240 ticks.
