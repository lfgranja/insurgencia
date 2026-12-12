# Gap interno — rede real (ADR-004) vs. código atual

- **Data**: 2026-12-12 · **Base**: `origin/dev = e56161f` · **Método**: inventário read-only do worktree `rede-real-076`.
- **Selos**: `[EV]` lido no código na data acima.

## Resumo executivo

O núcleo determinístico é reutilizável como verdade autoritativa (tick fixo,
fila ordenada de comandos, validação com anti-replay e hash canônico), mas
**não existe nenhum servidor de rede contínuo**: hoje o `Mundo` só recebe
comandos locais do cliente ou linhas de `stdin` em lote do servidor CLI, e
não há snapshot serializável do estado para distribuir a clientes remotos.
O maior bloqueador é a ausência conjunta de transporte + sessão + relógio de
tick do servidor.

## Tabela de gap

| Item | Estado | Evidência `[EV]` |
|---|---|---|
| Transporte/socket | AUSENTE | `crates/servidor/src/main.rs:4-7,118-128,212-215` lê `stdin` em lote e imprime hash por tick; `crates/servidor/Cargo.toml` depende só de `sim`; `crates/cliente/Cargo.toml` só Bevy + `sim` |
| Sessão/identidade de peer | PARCIAL | `crates/sim/src/lib.rs:895-941` `adicionar_jogador(peer_id: u64)` sem autenticação/capacidade; servidor deriva peers dos comandos (`main.rs:190-196`); `contratos` só enumera tipos `Join/JoinedAceito/...` |
| Tick/relógio | PARCIAL | 30 Hz determinístico (`sim:15`; `avancar_tick:1386-1406`); cliente usa acumulador local limitado; sem relógio de servidor, *input delay* ou tick-alvo no `Comando` (`sim:732-744`) |
| Input replicado | PARCIAL | `agendar_comando` em `VecDeque` (`sim:1378-1380`) + anti-replay `seq/request_id` (`ValidacaoComandos::validar:3636-3638`); geradores atuais são só local/`stdin` |
| Snapshot serializável | AUSENTE | `hash_estado` canônico existe (`sim:3257-3322`), mas serve para divergência, não distribuição; `Mundo` deriva só `Debug` (`sim:746-748`), sem `Clone/Serialize`; `contratos` tem só `SnapshotMeta.to_dict` + `normalizar_pacote` |
| Predição/reconciliação | AUSENTE | Cliente é espelho local autoritativo (`Simulacao(Mundo)` + `semear_espelho_local`); sem previsão de input, *rollback* ou reconciliação remota |
| Heartbeat/timeout/desconexão | AUSENTE | Sem `last_seen`/ping em `Jogador`; só remoção manual `remover_jogador` (`sim:943-950`) |
| Lobby/formação 5v5 | AUSENTE | `jogadores: BTreeMap` ilimitado; default `equipe=0`, `Funcao::Artesao`; sem filas, equipes balanceadas ou capacidade |
| Anti-cheat além do sim | PARCIAL | Existe validação no núcleo (ação, replay, nível, alcance, custo, cooldown); ausentes autenticidade do `peer_id` autodeclarado, rate-limit/anti-flood e sessão — cliente local é a autoridade hoje |
| NAT/hosting | AUSENTE | Nenhum listener, relay, STUN/TURN, discovery ou dependência de rede; `metricas` é telemetria sintética determinística, não medição de rede |

## Leitura para o assess

1. **Reutilizável sem mudança de regra**: `Mundo::avancar_tick` (ordem de
   fases é parte do determinismo/hash), `agendar_comando`, `ValidacaoComandos`,
   `hash_estado` como detector de divergência e o CLI atual como harness de
   teste determinístico.
2. **Peças novas obrigatórias em qualquer fatia de rede**: servidor contínuo
   com relógio próprio, sessão peer↔socket com autenticidade mínima,
   serialização de snapshot (ou lockstep de inputs + hash), tratamento de
   desconexão e capacidade/lobby mínimo da partida.
3. **Não inferir**: a presença de `contratos` (tipos de pacote e
   `SnapshotMeta`) documenta o contrato pretendido, não implementa
   transporte algum.
