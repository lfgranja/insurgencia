# Research — monopolio-local

## Fonte normativa
- GDD §10.7 (Aliança Mercantil, E) e §11 (estrangulamento econômico como caminho de vitória ativa).
- Regra canônica: 30 Ouro + 30 Fôlego, 1 s de execução, alcance 10 m, recarga 18 s, 8 s de monopólio com 5 Ouro/s para o time; só a Aliança coleta; outra Aliança não compra o mesmo ponto enquanto ativo.

## Código existente (origin/dev `6b15e03`)
- `Mundo::ouro` (reserva do time, no hash) e padrão de custo/recarga do `escambo` (ciclo 096: `CUSTO_ESCAMBO_*`, `RECARGA_ESCAMBO_TICKS`, `escambo_recarga_ticks` por jogador).
- `PontoDeColeta { id, posicao, ciclos_restantes, recarga_ticks, ciclo_ticks, coletor }` com `avancar_pontos_coleta` e `aplicar_coleta_ponto`; `ponto_coleta_id_em_ponto` resolve o destino.
- Validação por ação em `ValidacaoComandos::validar` (funções `validar_*` + `CodigoRecusa`); nível mínimo por ação em `nivel_minimo_para_acao` (E = nível 3); bloqueio por silêncio em `acao_bloqueada_por_silencio`.
- Hash: `serializar_pontos_coleta` (campo por ponto), string de jogador (recargas) e `ouro`.

## Lacunas e decisões
- O protótipo **não modela funções/classes por jogador**: "apenas a Aliança coleta" será modelado como "apenas o conjurador coleta" no ponto monopolizado.
- O Ouro é reserva única do time no protótipo: a renda de 5 Ouro/s entra em `Mundo::ouro`.
- Não há itens nem loja: nada a integrar com a Oficina de Campo.
