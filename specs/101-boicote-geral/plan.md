# Plan — 101 Boicote Geral

**Base**: `origin/dev` `157384c`; worktree `.specify/queue/worktrees/boicote-101`.
**Regra canônica**: GDD §10.7 (R) e §11.
**Constituição**: v1.2.2; R1 = `decision.md` `go`; R3 = 0; R6 N/A (BF-007).

## Superfície de código

- `crates/sim/src/lib.rs`: constantes; token em `ACOES_PERMITIDAS`; nível 6 e silêncio; campos em `Jogador`/`Mundo`; `iniciar_boicote`; `avancar_boicotes`; guards em `avancar_monopolios`, `creditar_travessias` e no avanço de coleta; hash.
- `crates/sim/tests/simulacao.rs`: cenários.
- `crates/servidor/tests/cli.rs` e `crates/sim/tests/simulacao.rs`: tripwires de contagem (33 ações; 26 com destino).
- Sem mudança de cliente.

## Contrato

- Token `boicote_geral`; destino obrigatório dentro do Delta; nível 6; bloqueada por silêncio.
- Canalização 45 ticks; 45 Fôlego + recarga 3600 no início; cancela por dano/`mover`.
- Janela de 300 ticks com equipe do conjurador; revela 150 ticks.
- Guards de renda: monopólio (dono de equipe diferente), travessia de rota (equipe diferente), ciclo de coleta (coletor de equipe diferente).

## Testes (T-)

- T-1 whitelist e destino obrigatório
- T-2 canalização de 45 ticks, janela 300 e recarga
- T-3 recusas: Fôlego, Delta, sem destino, nível, silêncio, partida encerrada
- T-4 recarga drena até zerar
- T-5 dano cancela sem devolver Fôlego; `mover` cancela
- T-6 monopólio inimigo suspenso e aliado rendendo; retomada
- T-7 rota inimiga não credita; aliada credita; retomada
- T-8 coleta de coletor inimigo não avança; aliado avança
- T-9 revelado de 150 ticks
- T-10 hash cobre os campos
- T-11 uma ativação por jogador por tick

## Riscos

- "Renda passiva" é adaptação de protótipo (reserva única): documentada na spec/research.
- Os guards entram em funções já cobertas por testes; mudanças de ordem podem alterar hashes existentes apenas quando o boicote está ativo (novo estado).

## Fora de mudança

- GDD, contratos, cliente, servidor.
