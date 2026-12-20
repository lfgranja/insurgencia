# Feature Specification: Limite de passos derivado do alvo (112)

**Feature Branch**: `112-limite-passos-espelho`
**Created**: 2026-12-20
**Status**: Draft
**Input**: Achado do ciclo 110/111: o cliente de teste truncava partidas longas por um teto fixo de 20.000 updates, não por lag de rede (confirmado por sonda em 2026-12-20).

## User Scenarios & Testing

### User Story 1 - Partida longa completa no espelho (Priority: P1)

O limite de updates do cliente de teste é derivado de `ticks_alvo` (base 20.000 + 100 por tick, saturando), de modo que partidas de centenas de ticks a milhares completam sem truncamento silencioso, mantendo uma trava anti-loop proporcional.

**Independent Test**: `cargo nextest run -p insurgencia-servidor --test rede -E 'test(recarga_completa)'`.

**Acceptance Scenarios**:

1. **Given** uma partida de 1300 ticks com coleta, **When** o ponto esgota e recarrega, **Then** o cliente completa todos os ticks e `materiais(coletor) >= 20`.
2. **Given** o limite derivado, **Then** uma partida de 1400 ticks sem rota também completa - **coberto só por sonda descartável** (não versionada); a prova determinística é o teste unitário de `limite_passos_para`.

### Edge Cases

- `ticks_alvo` negativo: satura em zero (`u64::try_from` falha → base).
- A trava anti-loop continua existindo (valor finito e proporcional).

## Requirements

### Functional Requirements

- **FR-112-001**: `limite_passos` DEVE ser derivado de `ticks_alvo`, com base 20.000 e 100 por tick, saturando.
- **FR-112-002**: Um teste de partida longa com recarga DEVE completar e creditar o 4º ciclo (falharia com o limite fixo antigo).
- **FR-112-003**: Nenhum código do `sim` muda; nenhum campo novo de protocolo.
- **FR-112-004**: Os testes existentes NÃO DEVEM mudar de comportamento.

### Key Entities

- `EstadoCliente.limite_passos`, `ServidorRede::ponto_coleta`, `materiais`.

## Out of Scope

- Os critérios ainda bloqueados por nível/protocolo (assess 111).
- Aceite em duas partidas; rede pública, lobby, contas (GDD §19).

## Success Criteria

### Measurable Outcomes

- **SC-112-001**: `cargo nextest run -p insurgencia-servidor --test rede` todo verde.
- **SC-112-002**: Partida de 1300 ticks completa e `materiais >= 20`.
- **SC-112-003**: `./verify.sh` → `ALL STAGES OK`.
