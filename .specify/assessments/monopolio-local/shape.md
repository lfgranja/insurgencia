# Shape — monopolio-local

## Opções
- **A. Estado no próprio ponto de coleta**: `PontoDeColeta` ganha `monopolio_ticks` e `monopolio_dono`; `avancar_monopolios` decrementa, credita 5 Ouro a cada 30 ticks e libera o ponto ao fim. Coleta só do dono enquanto ativo. Recarga no jogador.
- **B. Estrutura separada** (`BTreeMap<u64, Monopolio>`): mais um mapa para sincronizar com o ponto, remover ao expirar e cobrir no hash; sem ganho observável no protótipo.
- **C. Só renda de Ouro**, sem bloquear a coleta: não cumpre "apenas a Aliança extrai" (critério de aceitação do GDD).

## Escolha
**A**, por ser o menor estado novo coerente com o padrão existente (estoque/recarga/canalização já vivem no ponto), cobrir o critério de aceitação e manter o hash determinístico com dois campos por ponto.

## Riscos e mitigação
- Dupla contagem de renda no tick de expiração → crédito condicionado ao tick e teste de borda (240 ticks exatos).
- Bloqueio de coleta amplo demais (jogador único) → teste com dois jogadores: dono coleta, outro não.
- Mutação de recarga/estado fora do hash → teste dedicado de hash (muda o valor, muda o hash).
