# Feature Specification: Monopólio Local da Aliança Mercantil (097)

**Feature Branch**: `097-monopolio-local`

**Created**: 2026-12-18

**Status**: Draft

**Input**: GDD §10.7 (Aliança Mercantil, habilidade E) + backlog do ROADMAP (Fase 5).

## User Scenarios & Testing

### User Story 1 - Comprar um ponto de coleta (Priority: P1)

Um jogador junto a um ponto de coleta (≤10 m), com 30 de Fôlego e 30 de Ouro na reserva do time, ativa o monopólio: o ponto fica restrito a ele por 8 s e o time recebe 5 de Ouro por segundo.

**Why this priority**: é o E da Aliança Mercantil (regra canônica) e fecha um item da Fase 5 do backlog.

**Independent Test**: criar um mundo com jogador, ponto de coleta e Ouro; agendar `monopolio_local` no destino; avançar 240 ticks e observar o Ouro creditado e a expiração.

**Acceptance Scenarios**:

1. **Given** um ponto a ≤10 m e saldo suficiente, **When** o comando é aceito, **Then** o Ouro do time cai 30, o Fôlego cai 30 e a recarga vira 540 ticks.
2. **Given** monopólio ativo, **When** avançam 240 ticks, **Then** a cada 30 ticks o Ouro do time recebe +5 e ao fim o ponto é liberado.
3. **Given** monopólio expirado e recarga zerada, **When** o mesmo ponto é comprado de novo, **Then** é aceito.

### User Story 2 - Recusas determinísticas (Priority: P1)

**Why this priority**: comandos forjados não podem produzir efeito; toda recusa é um código estável.

**Independent Test**: para cada condição (sem Ouro, sem Fôlego, fora de alcance, ponto inexistente, recarga ativa, ponto já monopolizado), validar e conferir o `CodigoRecusa` exato, sem mudança de estado.

### User Story 3 - Coleta restrita ao dono (Priority: P2)

Com dois jogadores no ponto monopolizado, só o dono inicia e mantém o ciclo de coleta; o outro é ignorado enquanto o monopólio durar.

## Requirements

- **FR-097-1**: token `monopolio_local` no registro `ACOES_PERMITIDAS`; exige destino; nível mínimo 3 (slot E); bloqueada por silêncio.
- **FR-097-2**: validação: destino é ponto de coleta a ≤10 m do jogador; Fôlego ≥30; Ouro do time ≥30; recarga do jogador zerada; ponto sem monopólio ativo. Recusas: `DestinoInvalido`, `FolegoInsuficiente`, `SaldoInsuficiente`, `MonopolioEmRecarga`, `MonopolioAtivo`.
- **FR-097-3**: efeito: debita 30 de Ouro do time e 30 de Fôlego, zera→540 ticks de recarga, marca o ponto com 240 ticks de monopólio e dono = conjurador; a cada 30 ticks credita 5 de Ouro ao time; ao zerar, libera o ponto.
- **FR-097-4**: coleta no ponto monopolizado só pelo dono (início e manutenção do ciclo); outros jogadores não acumulam ciclo.
- **FR-097-5**: o hash canônico cobre `monopolio_ticks`/`monopolio_dono` por ponto e `monopolio_recarga_ticks` por jogador.
- **FR-097-6**: no máximo uma ativação por jogador por tick.

## Out of Scope

- W (Rotas Comerciais) e R (Boicote Geral) da Aliança.
- Itens, loja e Oficina de Campo.
- Funções/classes por jogador (o protótipo não as modela).
- Cliente (sem tecla/HUD neste ciclo, declarado) e rede real.

## Success Criteria

- `./verify.sh` verde no head do PR.
- Testes cobrindo cada FR, incluindo bloqueio de coleta com dois jogadores e mudança de hash quando o estado muda.
- Recusas asseridas por igualdade exata.
