# Feature Specification: Rede autoritativa em loopback (fatia mínima) (100)

**Feature Branch**: `100-rede-loopback`
**Created**: 2026-12-19
**Status**: Draft
**Input**: Assess `rede-real` `go` condicional (`.specify/assessments/rede-real/decision.md`, rodada 3) + autorização do SWE para loopback (2026-12-18) + ADR-004.

## User Scenarios & Testing

### User Story 1 - Servidor contínuo aceita dois clientes (Priority: P1)

Um processo servidor roda o `Mundo` autoritativo em ticks de 30 Hz, escuta só em loopback e aceita dois clientes simultâneos, publicando o endereço efêmero para quem for se conectar.

**Why this priority**: é a base de qualquer rede autoritativa e o primeiro critério do assess (`servidor contínuo + snapshot serializável mínimo em loopback (2 clientes, hash conferido)`).

**Independent Test**: subir o servidor, conectar dois clientes, avançar N ticks e verificar que ambos receberam snapshots com o mesmo `tick` e `hash`.

**Acceptance Scenarios**:

1. **Given** o servidor em `127.0.0.1:0`, **When** ele inicia, **Then** o endereço ligado é publicado e nenhuma interface externa é escutada.
2. **Given** dois clientes conectados, **When** o servidor avança um tick, **Then** ambos recebem o snapshot daquele tick.

### User Story 2 - Clientes convergem no hash (Priority: P1)

Cada cliente aplica os comandos e snapshots no seu `Mundo` espelho e compara o hash local com o hash autoritativo do servidor.

**Why this priority**: é o que prova a convergência determinística, não só o transporte.

**Independent Test**: rodar uma partida curta com comandos de `mover` e conferir `hash_estado()` igual nos três processos ao fim.

**Acceptance Scenarios**:

1. **Given** um comando aceito pelo servidor, **When** o snapshot do tick chega ao cliente, **Then** o hash local do cliente é igual ao do servidor.
2. **Given** divergência de hash, **When** o cliente a detecta, **Then** ele reporta o tick e encerra (nunca segue em silêncio).

### User Story 3 - Fronteira de segurança mínima (Priority: P1)

O servidor valida todo comando pelo `sim` (autoridade), limita a taxa por peer e não oferece join anônimo público (nada escuta fora de `127.0.0.1`).

**Why this priority**: condições CL-7 do assess desde o desenho; loopback reduz, mas não anula a disciplina.

**Independent Test**: enviar comandos forjados (peer não autorizado, seq repetido, ação inválida) e conferir a recusa estável sem mudança de estado.

## Requirements

- **FR-100-1**: o servidor escuta apenas em loopback (`127.0.0.1`); nenhuma porta pública é aberta; o endereço efêmero é publicado ao cliente pelo mecanismo de conexão.
- **FR-100-2**: `Snapshot` serializável mínimo com `tick`, `hash` canônico, `ouro` e estado dos jogadores (posição, vida, fôlego, seq/request_id), em ordem determinística; serialização sem `HashMap`.
- **FR-100-3**: servidor contínuo com loop de ticks de 30 Hz; dois clientes simultâneos; cada comando é validado por `ValidacaoComandos` antes de entrar no `Mundo`.
- **FR-100-4**: cliente conecta, recebe snapshots, mantém um `Mundo` espelho e envia comandos; um comando por tick por peer.
- **FR-100-5**: o cliente compara o hash do snapshot com o seu após aplicar e, em divergência, reporta tick e encerra.
- **FR-100-6**: condições CL-7 no desenho: identidade sempre do transporte (nunca do payload), validação autoritativa no servidor, teto de taxa por peer e replicação mínima; sem join anônimo público, token de produção, lobby ou contas.
- **FR-100-7**: determinismo preservado: o `sim` não ganha relógio nem aleatoriedade.
- **FR-100-8**: transporte = Lightyear UDP conforme ADR-004; a configuração de features e a entrada da dependência no workspace são detalhadas no plan e revistas no PR.

## Out of Scope

- LAN, NAT, relay, hosting público, deploy, contas, lobby, matchmaking e token de produção.
- 5v5 público, predição/rollback, interpolação e anti-cheat.
- Cliente gráfico: a fatia é headless (servidor + clientes de teste).
- Mudar regras canônicas do GDD.

## Success Criteria

- Dois clientes em loopback recebem snapshots por N ticks e terminam com o mesmo `hash_estado()` do servidor (a provar no ciclo de implementação).
- Nenhuma porta fora de `127.0.0.1` é aberta durante o teste em loopback (a extensão LAN usa bind em `0.0.0.0`, ver abaixo).
- Comandos forjados são recusados com código estável (`PeerNaoAutorizado`, `SeqOuRequestReplay`, `AcaoDesconhecida`) e sem mudança de estado.
- `./verify.sh` verde no head do PR.

## Extensão LAN (2026-12-19)

Autorização do SWE para rede além de loopback (rodada 4 do assess `rede-real`).

- **FR-100-9**: o servidor aceita um endereço de bind configurável (`ServidorRede::novo_em`), mantendo `127.0.0.1:0` como padrão de `ServidorRede::novo`.
- **FR-100-10**: com bind em `0.0.0.0`, dois clientes conectam pelo endereço IPv4 não-loopback da máquina e convergem no hash. O tráfego é endereçado ao IPv4 não-loopback (o roteamento local do kernel entrega via `lo`); duas máquinas `[NV]`.
- **FR-100-11**: LAN é tratada como rede confiável nesta fatia: sem token, sem lobby; o servidor só aceita o número esperado de peers e valida comandos por peer. Exposição pública, contas e deploy continuam fora (Tier 4).

### Extensão de autenticação (2026-12-19)

- **FR-100-12**: com token configurado, o servidor envia `Desafio{nonce}` e só atribui identidade após `Autenticacao{prova}` válida (SHA-256 de `token:nonce`); prova inválida recebe recusa estável e o link é ignorado.
- **FR-100-13**: sem token, o comportamento de loopback permanece inalterado.

### Entrada tardia e resync por histórico (2026-12-19)

- **FR-100-14**: o servidor pode iniciar com `jogadores_para_iniciar` e aceitar entrada tardia até `jogadores_maximos`; ao atribuir identidade a um link com a partida já iniciada, reenvia o histórico completo de ticks antes dos ticks ao vivo.
- **FR-100-15**: o cliente novo reconstrói o espelho aplicando o histórico em ordem estrita (buffer), confere o hash por tick e só envia comandos quando alcança o presente.
