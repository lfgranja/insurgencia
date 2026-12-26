# Feature Specification: Escambo e Monopólio com tecla e HUD no cliente

**Feature Branch**: `feature/099-escambo-monopolio-hud`

**Created**: 2026-12-26

**Status**: Draft

**Input**: Adicionar teclas de atalho e handlers de entrada ao cliente Bevy para as 3 ações já implementadas no `sim` mas sem interface: `escambo_materiais`, `escambo_suprimentos` e `monopólio_local` (ciclos 096 e 097).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Escambo de Materiais (Priority: P1)

Jogador próximo a um ponto de coleta pressiona `6` e converte 20 Ouro do time em 15 Materiais, desde que tenha Fôlego ≥ 10, Ouro ≥ 20 e não esteja em recarga de escambo.

**Why this priority**: Fecha o único gap de interface restante do escambo (ciclo 096 já implementou a lógica no `sim`).

**Independent Test**: Acionar a tecla `6` com os pré-requisitos atendidos agenda o comando `escambo_materiais` com destino no ponto de coleta mais próximo.

**Acceptance Scenarios**:

1. **Given** jogador a ≤3 m de um ponto de coleta, Fôlego ≥ 10, Ouro ≥ 20, recarga zerada, **When** pressiona `6`, **Then** agenda `escambo_materiais` com destino no ponto de coleta.
2. **Given** jogador fora do alcance ( >3 m) ou sem Ouro/Fôlego, **When** pressiona `6`, **Then** nenhum comando é agendado.

### User Story 2 - Escambo de Suprimentos (Priority: P2)

Jogador próximo a um ponto de coleta pressiona `7` e converte 20 Ouro do time em 15 Suprimentos, desde que tenha Fôlego ≥ 10, Ouro ≥ 20 e não esteja em recarga de escambo.

**Why this priority**: Espelha o escambo de materiais para suprimentos (mesma lógica, recurso diferente).

**Independent Test**: Acionar a tecla `7` com os pré-requisitos atendidos agenda o comando `escambo_suprimentos` com destino no ponto de coleta mais próximo.

**Acceptance Scenarios**:

1. **Given** jogador a ≤3 m de um ponto de coleta, Fôlego ≥ 10, Ouro ≥ 20, recarga zerada, **When** pressiona `7`, **Then** agenda `escambo_suprimentos` com destino no ponto de coleta.
2. **Given** jogador fora do alcance ou sem recursos, **When** pressiona `7`, **Then** nenhum comando é agendado.

### User Story 3 - Monopólio Local (Priority: P3)

Jogador de nível ≥ 3 próximo a um ponto de coleta pressiona `8` e compra o monopólio do ponto por 8 s, gastando 30 Fôlego e 30 Ouro, rendendo 5 Ouro/s ao time enquanto ativo.

**Why this priority**: Fecha o gap de interface do monopólio (ciclo 097 já implementou a lógica no `sim`); exige nível ≥ 3.

**Independent Test**: Acionar a tecla `8` com nível ≥ 3, Fôlego ≥ 30, Ouro ≥ 30, recarga zerada e ponto livre agenda `monopolio_local`.

**Acceptance Scenarios**:

1. **Given** jogador nível ≥ 3 a ≤10 m de ponto de coleta livre, Fôlego ≥ 30, Ouro ≥ 30, recarga zerada, **When** pressiona `8`, **Then** agenda `monopolio_local` com destino no ponto de coleta.
2. **Given** ponto já em monopólio ativo, nível < 3, ou sem recursos, **When** pressiona `8`, **Then** nenhum comando é agendado.

---

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: O cliente deve expor a tecla `6` para `escambo_materiais`, validando nível ≥ 1, Fôlego ≥ 10, Ouro ≥ 20, recarga zerada e destino num ponto de coleta a ≤ 3 m.
- **FR-002**: O cliente deve expor a tecla `7` para `escambo_suprimentos`, validando nível ≥ 1, Fôlego ≥ 10, Ouro ≥ 20, recarga zerada e destino num ponto de coleta a ≤ 3 m.
- **FR-003**: O cliente deve expor a tecla `8` para `monopolio_local`, validando nível ≥ 3, Fôlego ≥ 30, Ouro ≥ 30, recarga zerada, ponto de coleta livre e destino a ≤ 10 m.
- **FR-004**: Cada handler deve agendar o comando com `seq` e `request_id` monotônicos locais, sem destino quando a ação o dispensa e com destino no ponto de coleta quando exigido.
- **FR-005**: Em recusa do espelho local, os contadores locais de `seq`/`request_id` não avançam (mesmo contrato das demais ações pessoais).

### Key Entities

- **Ponto de Coleta**: alvo fixo no plano (`PontoDeColeta.posicao`), usado como destino de escambo (≤3 m) e monopólio (≤10 m); o monopólio exige que o ponto esteja livre (`monopolio_ticks == 0`).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Pressionar `6`/`7`/`8` com pré-requisitos atendidos agenda o respectivo comando no `sim` (verificado via testes de integração do cliente/lib).
- **SC-002**: Pressionar `6`/`7`/`8` fora do alcance ou sem recursos não agenda comando e não avança `seq`/`request_id`.
- **SC-003**: `./verify.sh` imprime `ALL STAGES OK` (check + clippy + testes + fmt) no worktree da feature.
- **SC-004**: Os 6 gates Python (`check_sdd_completeness.py`, `check_work_order_dag.py`, `check_task_id_uniqueness.py`, `check_converge_append_only.py`, `hub_docs_gate.py`, `check_asset_manifest.py`) passam.

## Assumptions

- As ações `escambo_materiais`, `escambo_suprimentos` e `monopolio_local` já existem em `ACOES_PERMITIDAS` no `sim` (ciclos 096/097) e exigem destino (`acao_exige_destino` = true).
- O ouro do time (`Mundo.ouro`) e os pontos de coleta (`Mundo.pontos_coleta`) são acessíveis no espelho do cliente.
- Teclas `6`/`7`/`8` (`Digit6`/`Digit7`/`Digit8`) estão livres no esquema de controle atual.

## Contexto e Orçamento *(padrão do hub MDMV — documental)*

> Esta seção é aditiva e **documental**: nenhum gate determinístico lê templates.

Para specs deste hub, copie `.specify/templates/context-budget-manifest-template.json` para
`specs/[###-feature-name]/examples/context-budget-manifest.json`, preencha `cycle_id`, os caps
declarados e `output_handles[]`, e valide com:

```bash
python3 scripts/ci/check_context_budget.py specs/[###-feature-name]/examples/context-budget-manifest.json
```

O manifesto é declarativo e opt-in; honestidade dos rótulos e limites de autoridade estão em
`docs/governance/context-budget-manifest.md`. Não use esta seção como checklist embutido —
checklists ficam em `checklists/requirements-quality.md`.
