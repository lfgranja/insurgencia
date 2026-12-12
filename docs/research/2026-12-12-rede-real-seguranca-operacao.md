# Rede real — segurança e operação de um servidor autoritativo 5v5 exposto

- **Data:** 2026-12-12 · **Natureza:** pesquisa (sem implementação) · **Veredito
  de desenho:** `go` **condicional** para MVP **convite-only** em servidor
  público **do operador** (IP público + 1 porta UDP aberta/redirecionada) —
  condicional de desenho, pendente de NC-3 (autorização SWE) + spike; o
  `decision.md` do assess é `needs-clarification` e nada aqui autoriza specify.
  `no-go` para servidor público anônimo, autenticação `Manual`, replicação
  integral do estado ou sem limites de taxa. Sem conta central — compatível
  com o princípio IV (`.specify/memory/constitution.md:29-33`).
- **Estado do repo:** Lightyear está só na ADR-004; ausente de `Cargo.toml`/`Cargo.lock`
  (grep em 2026-12-12: 0 ocorrências) e o servidor atual é CLI por `stdin`
  (`crates/servidor/src/main.rs:4-7`). Nada abaixo afirma rede existente.

## Veredito por item

### 1. Cliente malicioso forjando `peer_id`/comandos — **BLOQUEADOR (mitigável no desenho)**

- Hoje o `peer_id` é auto-declarado: o CLI cria jogadores a partir dos próprios
  comandos (`crates/servidor/src/main.rs:190-196`); exposto como está, qualquer um
  age como qualquer jogador.
- `crates/contratos` **já filtra chaves, não valores**: `normalizar_pacote`
  (`crates/contratos/src/lib.rs:180-211`) só sobrescreve chaves previstas por tipo e
  descarta forjadas (teste em `crates/contratos/tests/protocolo.rs:69-91`), mas não
  valida tipo/faixa nem vincula identidade — e o pacote `Comando` nem tem campo de
  par (`crates/contratos/src/lib.rs:159-165`).
- Mitigação exigida: identidade vem da conexão, nunca do payload — mapear o
  `RemoteId`/`PeerId` do link Netcode (E1) para o `peer_id` da sim **no servidor**;
  campo de identidade vindo do cliente é ignorado. Teste de forja obrigatório no gate.

### 2. Validação autoritativa e limites de taxa — **BLOQUEADOR**

- `ValidacaoComandos::validar` (`crates/sim/src/lib.rs:3623-3763`) confere par
  existente, replay de `seq`/`request_id`, ação permitida, alcance e custo — mas é
  **opt-in**: `fase_skills` não revalida (o próprio código registra em `:1440-1443`);
  `mover` aplica o destino direto (`:1464-1482`, teleporte se o chamador pular a
  validação) e atualiza os monotônicos sem checar replay (`:1527-1530`).
- `agendar_comando` empilha sem limite (`:1378-1380`): cliente autenticado pode
  inundar o tick de 30 Hz com comandos monotônicos válidos (E4, E7).
- Condição de `go`: revalidação **dentro** do caminho de rede (antes de agendar, com
  coordenadas finitas — o CLI já rejeita não-finitas em
  `crates/servidor/src/main.rs:58-67`), tetos de comandos/par/tick e de bytes/link,
  e descarte em vez de espera. Limites exatos: **[NV]** (calibrar com partida real).

### 3. Identidade/autenticação sem conta central — **BLOQUEADOR para join anônimo; resolvido p/ convite**

- No Netcode/Lightyear, conectar exige `ConnectToken` que só o backend emissor e o
  servidor leem (chave privada compartilhada entre eles), e o próprio Lightyear
  **não** entrega o token de forma segura — é responsabilidade da app (E2, E5).
- `Authentication::Manual` (token montado no cliente, chave no binário) é para
  teste: em cliente open-source, qualquer um cunha token para qualquer `client_id`
  (E1, E2) → impersonação total. **Proibido em servidor exposto.**
- Desenho soberano sem autoridade central: **cada operador é seu próprio emissor** —
  par de chaves por servidor (fora do repo/cliente), token de uso único e curto
  distribuído fora de banda ou por HTTPS do próprio operador (E2, E5). Lobby
  convite-only no MVP; join público anônimo = Sybil/griefing sem custo → pós-MVP.
- Caminho Steam do Lightyear (E2) criaria dependência proprietária no caminho
  crítico — incompatível com o princípio IV; fora do escopo.

### 4. Vazamento de estado/hash — **BLOQUEADOR se replicar integral; hash isolado = pós-MVP/[NV]**

- `Jogador` mistura estado público e interno (`seq`/`request_id`, recargas,
  `invisivel_ticks`, alvos de habilidades — `crates/sim/src/lib.rs:458-545`) e
  `hash_estado` serializa tudo (incl. esses campos e `ultima_recusa`) em SHA-256
  (`:2972-3039`, `:3257-3322`). Replicar a struct inteira para todos entrega
  posição/temporizadores de jogador invisível etc. (E3).
- Condição: replicar o **mínimo público** por componente (posição, vida, equipe…) e
  nada de monotônicos/recargas/alvos; Lightyear tem visibilidade por par
  entidade-link justamente contra trapaça (E3). Enviar só o hash a todos vira oráculo
  de igualdade sobre campos ocultos de baixa entropia — risco **[NV]**; manter hash
  para diagnóstico local do dono até haver política pública.

### 5. DoS/flood UDP — **BLOQUEADOR sem Netcode+tetos; volumétrico de origem válida = risco aceito no convite**

- UDP cru não tem congestion control; a aplicação deve limitar taxa e ter
  circuit-breaker (E7). Servidor que responde maior que a requisição vira
  amplificador — o Netcode exige resposta **menor** que a requisição, ignora
  malformado com trabalho mínimo e usa challenge token contra fonte forjada
  (E5); o DTLS 1.3 faz o equivalente com cookie de roteabilidade (§5.1) e deixa
  claro que **não** defende flood de IP válido (E6).
- Condição: camada Netcode (ou DTLS/WebTransport) sempre, slots = tamanho da
  partida, teto de banda por link (E4) e rate de novas conexões pré-auth.
  Saturação de link por botnet continua possível — no MVP convite-only é risco
  operacional do operador (firewall/provedor); servidor público gratuito sem essa
  camada = `no-go` (provedor/custo: **[NV]**, sem fonte de provedor consultada).

### 6. NAT/port-forward/STUN/TURN — **fora do mínimo (pós-MVP), não bloqueia o escopo definido**

- Cliente atrás de NAT **funciona** no desenho: ele inicia outbound UDP ao servidor
  público — nenhum STUN/TURN é necessário para cliente→servidor dedicado (E8, E9).
- Servidor atrás de NAT/CGNAT sem IP público nem forward **não** é alcançável:
  STUN só revela o endereço mapeado e não é solução de travessia por si (E8);
  tornar-se alcançável exigiria ICE completo — que assume sinalização externa (E9)
  — ou relay TURN, de alto custo de banda para quem provê e recomendado só quando
  não há caminho direto (E10). Manter relay central opcional contradiz o IV.
- Escopo mínimo explícito: servidor com IPv4/IPv6 público + porta UDP
  redirecionada; "hospedar de casa atrás de CGNAT" = pós-MVP.

### 7. Hosting (quem roda, porta, deploy) — **não bloqueador técnico; governança é do SWE**

- Quem roda é o operador do servidor (jogador/comunidade/infra do projeto) — é
  exatamente o modelo soberano do princípio IV. Uma porta UDP do `LocalAddr` do
  servidor Netcode (E1); em `0.0.0.0` o SO atribui a porta e o Lightyear atualiza o
  endereço (E1). Chave privada do servidor **nunca** em repo/cliente; rotação é
  problema do operador.
- Deploy/promoção são competência exclusiva do SWE
  (`.specify/memory/constitution.md:67-68`) — nenhum deploy automático neste ciclo.

### 8. Telemetria/privacidade — **pós-MVP, com condições já valendo**

- Hoje `crates/metricas` é sintética e determinística, sem relógio/rede/arquivos
  (`crates/metricas/src/lib.rs:4-9`, `:300-301`) — não é telemetria de rede.
- Endereços IP são informação sensível e a negociação os expõe a terceiros em rede
  (E9 §19.1); no modelo dedicado, o IP do cliente é visível **ao operador** (ele
  precisa responder) — nunca replicar IPs/identidades de transporte aos demais
  jogadores. Condições MVP: zero upload de telemetria, logs locais sem
  token/chaves, `user_data` do token sem PII (E5 traz 256 bytes livres — não usar
  para dados pessoais). Base legal BR (LGPD): **[NV]** — não avaliada aqui.

## Fontes primárias (acesso em 2026-12-12; afirmações carregadas buscam ≥2 fontes, subclaims de fonte única marcados no texto)

| ID | Título — acesso 2026-12-12 |
|---|---|
| E1 | Lightyear book — *Setting up the client and server* — https://cbournhonesque.github.io/lightyear/book/tutorial/build_client_server.html |
| E2 | Lightyear book — *Connection* (Netcode, `ConnectToken`, `Manual` p/ teste) — https://cbournhonesque.github.io/lightyear/book/concepts/connection/title.html |
| E3 | Lightyear book — *Interest management* — https://cbournhonesque.github.io/lightyear/book/concepts/advanced_replication/interest_management.html |
| E4 | Lightyear book — *Bandwidth management* — https://cbournhonesque.github.io/lightyear/book/concepts/advanced_replication/bandwidth_management.html |
| E5 | netcode 1.03 — *STANDARD.md* (token, challenge token, anti-amplificação) — https://github.com/mas-bandwidth/netcode/blob/main/STANDARD.md |
| E6 | IETF RFC 9147 — *DTLS Protocol Version 1.3* (§5.1 cookie/DoS) — https://www.rfc-editor.org/rfc/rfc9147.txt |
| E7 | IETF RFC 8085 — *UDP Usage Guidelines* (BCP 145) — https://www.rfc-editor.org/rfc/rfc8085.txt |
| E8 | IETF RFC 8489 — *STUN* ("not a NAT traversal solution by itself") — https://www.rfc-editor.org/rfc/rfc8489.txt |
| E9 | IETF RFC 8445 — *ICE* (TURN/STUN, ICE-Lite §2.5, privacidade §19.1) — https://www.rfc-editor.org/rfc/rfc8445.txt |
| E10 | IETF RFC 8656 — *TURN* (relay e custo de banda) — https://www.rfc-editor.org/rfc/rfc8656.txt |
| E11 | Lightyear (GitHub) — *servidor autoritativo; Bevy 0.20 + lightyear 0.31* — https://github.com/cBournhonesque/lightyear |

Ressalva: o book consultado pode refletir API posterior à 0.31 pinada na ADR-004;
nomes como `Authentication::Manual`/`NetcodeServer` precisam de conferência na
versão fixada na implementação — **[NV]** até lá. Afirmações sobre o repo citam
path:linha do HEAD `e56161f`.
