# Feature Specification: Boicote Geral da Aliança Mercantil (101)

**Feature Branch**: `101-boicote-geral`
**Created**: 2026-12-19
**Status**: Draft
**Input**: GDD §10.7 (Aliança Mercantil, habilidade R) + backlog do ROADMAP (Fase 5).

## User Scenarios & Testing

### User Story 1 - Abrir a janela de boicote (Priority: P1)

Um jogador da Aliança com 45 de Fôlego canaliza por 1,5 s apontando para dentro do Delta e abre uma janela de 10 s em que a renda inimiga é suspensa.

**Why this priority**: é o R da Aliança (regra canônica) e fecha mais um item da Fase 5.

**Independent Test**: criar um mundo com jogador, destino no Delta, agendar `boicote_geral`, avançar 45 ticks e observar `boicote_ticks = 300` e a recarga fixada.

**Acceptance Scenarios**:

1. **Given** destino no Delta e Fôlego suficiente, **When** a canalização completa, **Then** o Fôlego cai 45, a recarga vira 3600 ticks e a janela tem 300 ticks.
2. **Given** a janela ativa, **When** avançam 300 ticks, **Then** o boicote expira e as fontes voltam a render.

### User Story 2 - Renda inimiga suspensa (Priority: P1)

**Why this priority**: é o efeito canônico (congelar a renda inimiga, inclusive de Camponeses).

**Independent Test**: com monopólio inimigo ativo, rota inimiga e coletor inimigo num ponto, avançar ticks durante a janela e conferir que o Ouro e o ciclo não avançam; ao fim, voltam.

**Acceptance Scenarios**:

1. **Given** monopólio de jogador inimigo, **When** a janela está ativa, **Then** nenhum Ouro é creditado; aliado do conjurador continua rendendo.
2. **Given** rota de equipe inimiga, **When** um aliado dela tenta cruzar durante a janela, **Then** nada é creditado; ao fim da janela, volta a creditar.
3. **Given** coletor inimigo num ponto, **When** a janela está ativa, **Then** o ciclo de coleta não avança.

### User Story 3 - Recusas e revelação (Priority: P1)

**Independent Test**: para cada condição (sem Fôlego, recarga, fora do Delta, sem destino, silêncio, nível < 6, partida encerrada), validar e conferir o `CodigoRecusa` exato; conferir `revelado_ticks = 150` após o cast.

## Requirements

- **FR-101-1**: token `boicote_geral` no registro; exige destino; nível mínimo 6 (slot R); bloqueada por silêncio.
- **FR-101-2**: validação: destino dentro do Delta, Fôlego ≥45, recarga zerada, partida em curso. Recusas: `DestinoInvalido`, `FolegoInsuficiente`, `AcaoBloqueada`.
- **FR-101-3**: canalização de 45 ticks; Fôlego debitado e recarga de 3600 ticks fixada no início; dano ou `mover` cancelam sem devolver o custo.
- **FR-101-4**: conclusão: `boicote_ticks = 300` e `boicote_equipe = equipe do conjurador`; `revelado_ticks = 150` no conjurador.
- **FR-101-5**: durante a janela: crédito de monopólio cujo dono é de equipe diferente é suspenso; rota de equipe diferente não credita travessia; ciclo de coleta de coletor de equipe diferente não avança.
- **FR-101-6**: ao expirar, nada é restaurado além do simples fim da janela (as fontes retomam do estado corrente, sem perder progresso).
- **FR-101-7**: o hash cobre `boicote_ticks`/`boicote_equipe` do Mundo e `boicote_ticks`/`boicote_destino`/`boicote_recarga_ticks` do jogador.
- **FR-101-8**: no máximo uma ativação/canalização por jogador por tick.

## Out of Scope

- Oficina de Campo (Artesão W) e itens.
- Reservas de Ouro por equipe.
- Mapa desenhado do Delta; cliente (tecla/HUD) e rede real.

## Success Criteria

- `./verify.sh` verde no head do PR.
- Testes cobrindo cada FR, incluindo suspensão dos três tipos de renda e retomada após a janela.
- Recusas asseridas por igualdade exata.
