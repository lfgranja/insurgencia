# Analise — Feature 145: Escambo e Monopólio com tecla e HUD no cliente

*(read-only: escreve apenas observações em `.specify/`)*

## Blast radius

O alterado fica restrito a `crates/cliente/src/main.rs` (3 novos handlers + 3 registros de sistema + 1 helper puro). Não toca `sim`, `rede`, `servidor`, `contratos` nem `metricas`. O hash de estado (`hash_estado`) não é afetado porque não acrescento estado novo.

## Rastreabilidade

- Ações já existem em `ACOES_PERMITIDAS` no `sim` (ciclos 096 `escambo_*` e 097 `monopolio_local`); `acao_exige_destino` = true para as 3, portanto o servidor exige `[x y]`.
- Custos e alcance já definidos no `sim`: `CUSTO_ESCAMBO_FOLEGO=10`, `CUSTO_ESCAMBO_OURO=20`, `RECARGA_ESCAMBO_TICKS=240`, `ALCANCE_ESCAMBO_M=3.0`; `CUSTO_MONOPOLIO_FOLEGO=30`, `CUSTO_MONOPOLIO_OURO=30`, `RECARGA_MONOPOLIO_TICKS=540`, `ALCANCE_MONOPOLIO_M=10.0`, `DURACAO_MONOPOLIO_TICKS=240`.
- `nivel_minimo_para_acao`: `monopolio_local` = 3; escambos = 1 (não estão na lista especial).

## Decisões de interface

- Teclas `Digit6`/`Digit7`/`Digit8` (livres no esquema atual; letras todas ocupadas, Digit1–5 usadas nos slots).
- Destino = ponto de coleta mais próximo do jogador (helper análogo a `posicao_no_mais_proximo`), ancorado via `aproximar_no` não se aplica (ponto de coleta, não Nó); usar a posição exata do ponto mais próximo dentro do alcance.
- Validação no espelho local antes de agendar, com monotônicos preservados em recusa (contrato idêntico a `solicitar_sabotagem_estrutural`/`solicitar_linha_defesa`).
