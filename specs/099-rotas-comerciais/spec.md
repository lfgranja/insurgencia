# Feature Specification: Rotas Comerciais da Aliança Mercantil (099)

**Feature Branch**: `099-rotas-comerciais`
**Created**: 2026-12-18
**Status**: Draft
**Input**: GDD §10.7 (Aliança Mercantil, habilidade W) + backlog do ROADMAP (Fase 5).

## User Scenarios & Testing

### User Story 1 - Abrir uma rota (Priority: P1)

Um jogador da Aliança com 35 de Fôlego canaliza por 2 s até um destino a ≤12 m e abre uma passagem de 20 s entre sua posição e o destino.

**Why this priority**: é o W da Aliança Mercantil (regra canônica) e fecha um item da Fase 5 do backlog.

**Independent Test**: criar um mundo com jogador, agendar `rotas_comerciais` no destino, avançar 60 ticks e observar a rota criada com 600 ticks de duração.

**Acceptance Scenarios**:

1. **Given** um destino a ≤12 m e Fôlego suficiente, **When** a canalização completa, **Then** o Fôlego cai 35, a recarga vira 750 ticks e existe uma rota de 600 ticks.
2. **Given** a rota ativa, **When** avançam 600 ticks, **Then** a rota é removida.

### User Story 2 - Travessia aliada rende Ouro (Priority: P1)

**Why this priority**: é o efeito econômico canônico da rota.

**Independent Test**: com uma rota ativa, mover um aliado cruzando o segmento e conferir +10 de Ouro; repetir até 8 e conferir que a 9ª não credita.

**Acceptance Scenarios**:

1. **Given** uma rota aliada ativa, **When** um aliado se move cruzando o segmento, **Then** a reserva do time recebe 10 de Ouro e a rota conta 1 travessia.
2. **Given** a rota com 8 travessias, **When** outro aliado cruza, **Then** nada é creditado.
3. **Given** um inimigo do dono, **When** ele cruza a rota, **Then** nada é creditado nem contado.

### User Story 3 - Recusas e cancelamento (Priority: P1)

**Why this priority**: comandos forjados não podem produzir efeito; toda recusa é um código estável.

**Independent Test**: para cada condição (sem Fôlego, em recarga, fora de 12 m, sem destino, silenciado), validar e conferir o `CodigoRecusa` exato; para dano/movimento durante a canalização, conferir que a rota não nasce e o Fôlego não volta.

**Acceptance Scenarios**:

1. **Given** dano durante a canalização, **When** o jogador termina de canalizar, **Then** nenhuma rota existe e o Fôlego permanece debitado.
2. **Given** recarga ativa, **When** o comando é validado, **Then** a recusa é `AcaoBloqueada` (recarga) sem mudança de estado.

## Requirements

- **FR-099-1**: token `rotas_comerciais` no registro `ACOES_PERMITIDAS`; exige destino; nível mínimo 2 (slot W); bloqueada por silêncio.
- **FR-099-2**: validação: destino presente, a ≤12 m do jogador; Fôlego ≥35; recarga zerada. Recusas: `DestinoInvalido`, `FolegoInsuficiente`, `AcaoBloqueada`.
- **FR-099-3**: canalização: 60 ticks; Fôlego debitado e recarga de 750 ticks fixada no início; dano ou `mover` cancelam sem devolver o custo.
- **FR-099-4**: conclusão: cria `Rota` com id monotônico, dono, equipe, `inicio` = posição do jogador na conclusão, `fim` = destino, 600 ticks e 0 travessias.
- **FR-099-5**: travessia: no `mover`, se o segmento percorrido cruza a rota de um aliado (mesma `equipe`) e `travessias < 8`, incrementa travessias e credita 10 de Ouro ao time.
- **FR-099-6**: expiração: a rota perde 1 tick por tick do mundo e é removida ao zerar.
- **FR-099-7**: o hash canônico cobre `rota_ticks`, `rota_destino`, `rota_recarga_ticks` por jogador e id/dono/equipe/início/fim/ticks/travessias por rota.
- **FR-099-8**: no máximo uma ativação/canalização por jogador por tick.

## Out of Scope

- R (Boicote Geral) da Aliança e fechamento de rotas inimigas.
- Itens, loja e Oficina de Campo (Artesão W).
- Mapa posicional de ilhas (o protótipo não o tem).
- Cliente (sem tecla/HUD neste ciclo, declarado) e rede real.

## Success Criteria

- `./verify.sh` verde no head do PR.
- Testes cobrindo cada FR, incluindo limite de 8 travessias, travessia inimiga sem crédito e cancelamento por dano.
- Recusas asseridas por igualdade exata.
