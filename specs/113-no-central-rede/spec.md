# Feature Specification: Conversão de Nó na rede após subir de nível (113)

**Feature Branch**: `113-no-central-rede`
**Created**: 2026-12-20
**Status**: Concluído (2026-12-20)
**Input**: GDD §6.2/§16.4: só Propaganda canalizada de 20 s converte um Nó de Controle; cada Nó convertido remove 30 de Resistência Ideológica. Revisita o defer do assess 111.

## User Scenarios & Testing

### User Story 1 - Canalização no Nó converte após o nível 3 (Priority: P1)

O jogador vai ao ponto exato do Nó 1 em (0.5, 0), espera até o nível 3 (~1800 ticks), envia `propaganda_no` e permanece; após 600 ticks de canalização o servidor converte o Nó e a Resistência cai de 100 para 70.

**Independent Test**: `cargo nextest run -p insurgencia-servidor --test rede -E 'test(conversao_de_no)'`.

**Acceptance Scenarios**:

1. **Given** o mundo semeado, **When** o jogador canaliza 20 s no Nó 1 já no nível 3, **Then** `resistencia_ideologica() == 70` e o Nó 1 está convertido.
2. **Then** os clientes não divergem.
3. **Given** nível insuficiente (antes de 1800), **Then** o comando é recusado (`acao bloqueada por nivel`) - comportamento do `sim` já documentado no assess 111.

### Edge Cases

- A partida é longa (~2600 ticks ≈ 87 s); o limite de passos derivado (112) é o que a viabiliza.
- O jogador precisa permanecer no ponto exato durante a canalização; o roteiro não envia mais movimentos.

## Requirements

### Functional Requirements

- **FR-113-001**: `ServidorRede` DEVE expor `resistencia_ideologica()` somente-leitura.
- **FR-113-002**: `ServidorRede` DEVE expor `nos_estado()` `(id, propaganda_ticks, convertido)`.
- **FR-113-003**: Após nível 3 e 600 ticks de canalização no Nó 1, a Resistência DEVE ser 70.
- **FR-113-004**: Nenhum código de produção do `sim` muda; nenhum campo novo de protocolo.
- **FR-113-005**: Os clientes NÃO DEVEM divergir.

### Key Entities

- `ServidorRede`, `Mundo.nos`/`resistencia_ideologica`, `Jogador.nivel`/`no_alvo`/`propaganda_ticks`.

## Out of Scope

- Conversão dos 3 Nós / vitória completa e aceite em duas partidas.
- Transportar nível/função no protocolo (assess 111, opção B) - exigiria ADR.

## Success Criteria

### Measurable Outcomes

- **SC-113-001**: `cargo nextest run -p insurgencia-servidor --test rede` todo verde.
- **SC-113-002**: `resistencia_ideologica() == 70` e Nó 1 convertido.
- **SC-113-003**: `./verify.sh` → `ALL STAGES OK`.
