# Research — oficina-de-campo

- **Pergunta decisória**: o GDD define o suficiente para implementar a Oficina sem inventar regra?
- **Selos**: `[EV]` GDD/código lidos; `[INF]` interpretação de protótipo.

## Regra canônica

- `[EV]` Custo 35 Fôlego + 20 Materiais; canalização de 2 s; alcance 3 m; recarga 20 s; banca por 45 s; raio de atendimento 5 m.
- `[EV]` A Oficina oferece exatamente os três itens tier 1: Bandagem de Lona (50 Ouro + 10 Materiais, +150 de vida), Alavanca (60 Ouro + 15 Materiais, +10% de dano a estruturas de desafio por 60 s), Ração (40 Ouro + 10 Suprimentos, +20% de regeneração de vida por 60 s).
- `[EV]` Itens tier 2/3 só na Comuna; a Oficina nunca os oferece.

## O que o protótipo tem

- `[EV]` `Mundo::ouro` (reserva do time), `Jogador.materiais/suprimentos/vida`, `VIDA_MAXIMA`, resiliência (recuperação de vida) em `avancar_resiliencia`, Nós como estruturas de desafio, padrões de estrutura com expiração em `Ponte`/`Rota`.
- `[EV]` Não existe inventário nem tabela de itens.

## Respostas às NCs

- **NC-1** `[INF]`: três ações de compra (`comprar_bandagem`, `comprar_alavanca`, `comprar_racao`), seguindo o padrão de ações separadas por skill; o destino é o ponto da Oficina (≤5 m).
- **NC-2** `[INF]`: no protótipo, "estrutura de desafio" = Nó de Controle (o alvo do `atacar_no`), e o bônus da Alavanca incide no dano de `atacar_no`; "+20% de regeneração" aplica-se multiplicando o acúmulo de resiliência por 6/5 (limiar efetivo = `limiar * 5 / 6`, arredondado para baixo).
- **NC-3** `[INF]`: sem inventário; o efeito é imediato (Bandagem cura) ou vira buff temporário no `Jogador` (Alavanca/Ração). Compras repetidas renovam o buff.

## Fontes

- `docs/GDD - Insurgência.md` §10.3, §11.4, §11.5.
- `crates/sim/src/lib.rs` (`avancar_resiliencia`, `aplicar_atacar_no`, `Ponte`/`Rota`).
