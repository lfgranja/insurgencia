# Research — ataque_forte: canalização e recarga

## Eixo 1 — estado atual do código

- `crates/sim/src/lib.rs`: `aplicar_ataque` aplica `DANO_ATAQUE` imediatamente no tick do comando, sem preparo nem recarga.
- `validar_ataque_forte` valida apenas alvo, alcance de contato e Fôlego.
- Constantes existentes: `CUSTO_ATAQUE_FOLEGO = 30`, `DANO_ATAQUE = 10`, `ALCANCE_CONTATO_M = 2.0`, `TICKS_COMBATE = 90` (`[HIPÓTESE]`).
- `fase_skills` processa `atacar_forte` na ordem fixa do tick; `avancar_tick` tem fases automáticas antes de `fase_skills`.
- `hash_estado()` serializa `Jogador` em `serializar_jogadores`; novos campos precisam entrar lá.
- `CodigoRecusa` é enum tipado com strings estáveis; CLI e testes assertam.

## Conclusão

A correção é local ao crate `sim`: 3 campos novos em `Jogador`, 2 constantes `TICKS_*`, uma fase automática `avancar_ataques_fortes`, um variante de `CodigoRecusa`, atualização da serialização e testes.
