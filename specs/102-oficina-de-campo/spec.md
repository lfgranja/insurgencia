# Feature Specification: Oficina de Campo do Artesão (102)

**Feature Branch**: `102-oficina-de-campo`
**Created**: 2026-12-19
**Status**: Draft
**Input**: GDD §10.3 (Artesão W) + §11.5 (itens tier 1) + backlog da Fase 5.

## User Scenarios & Testing

### User Story 1 - Abrir a banca (Priority: P1)

Um Artesão com 35 de Fôlego e 20 Materiais canaliza por 2 s até um ponto a ≤3 m e ergue uma Oficina de Campo que fica ativa por 45 s.

**Independent Test**: mundo com jogador e Materiais; agendar `oficina_de_campo`; avançar 60 ticks; conferir a estrutura com 1350 ticks e o débito.

**Acceptance Scenarios**:

1. **Given** saldo e destino a ≤3 m, **When** a canalização completa, **Then** existem Fôlego−35, Materiais−20, recarga 600 e uma banca de 1350 ticks.
2. **Given** a banca ativa, **When** avançam 1350 ticks, **Then** ela é removida.

### User Story 2 - Comprar os três itens tier 1 (Priority: P1)

**Independent Test**: com banca aliada a ≤5 m e saldo, comprar cada item e conferir o débito e o efeito exato.

**Acceptance Scenarios**:

1. **Given** vida abaixo do máximo, **When** compra Bandagem, **Then** 50 Ouro e 10 Materiais saem e a vida sobe 150 (cap `VIDA_MAXIMA`).
2. **Given** saldo, **When** compra Alavanca, **Then** 60 Ouro e 15 Materiais saem e `alavanca_ticks = 1800`.
3. **Given** saldo, **When** compra Ração, **Then** 40 Ouro e 10 Suprimentos saem e `racao_ticks = 1800`.

### User Story 3 - Recusas determinísticas (Priority: P1)

**Independent Test**: para cada condição (fora de 5 m, banca inexistente/expirada, banca inimiga, sem Ouro/Materiais/Suprimentos), validar e conferir o `CodigoRecusa` exato.

## Requirements

- **FR-102-1**: token `oficina_de_campo` no registro; exige destino; nível 2 (slot W); bloqueada por silêncio.
- **FR-102-2**: validação da Oficina: destino a ≤3 m, Fôlego ≥35, Materiais ≥20, recarga zerada. Recusas: `DestinoInvalido`, `FolegoInsuficiente`, `SaldoInsuficiente`, `AcaoBloqueada`.
- **FR-102-3**: canalização de 60 ticks; cancelada por dano ou `mover`; Fôlego/Materiais debitados e recarga de 600 ticks fixada no início; conclusão cria `Oficina` no destino com 1350 ticks, dono e equipe.
- **FR-102-4**: tokens `comprar_bandagem`, `comprar_alavanca` e `comprar_racao`; destino na banca (≤5 m de uma Oficina ativa aliada); sem nível próprio (nível 1); sem custo de Fôlego.
- **FR-102-5**: Bandagem: 50 Ouro + 10 Materiais → +150 vida (cap `VIDA_MAXIMA`).
- **FR-102-6**: Alavanca: 60 Ouro + 15 Materiais → `alavanca_ticks = 1800`; enquanto ativo, +10% de dano em `atacar_no` (estrutura de desafio = Nó).
- **FR-102-7**: Ração: 40 Ouro + 10 Suprimentos → `racao_ticks = 1800`; enquanto ativo, limiar de resiliência efetivo = `limiar * 5 / 6` (−20% no caso base).
- **FR-102-8**: a Oficina expira em 1350 ticks; compras só com banca ativa.
- **FR-102-9**: o hash cobre `oficinas`, `alavanca_ticks`, `racao_ticks`, canalização e recarga da Oficina.
- **FR-102-10**: uma ativação/compra por jogador por tick.

## Out of Scope

- Itens tier 2/3 e loja da Comuna; inventário e equipamento.
- Cliente (tecla/HUD) e rede real.

## Success Criteria

- `./verify.sh` verde no head do PR.
- Testes cobrindo cada FR, incluindo os três itens, expiração e recusas exatas.
