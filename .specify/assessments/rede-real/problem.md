# Problem Definition: sair do espelho local para partida autoritativa em rede

- **Slug**: rede-real
- **Created**: 2026-12-12
- **Inputs used**: intake.md | docs/research/2026-12-12-rede-real-gap-interno.md | docs/research/2026-12-12-rede-real-lightyear.md | GDD §14/§16 | ADR-004

## Problem Statement

O Insurgência se define como MOBA 5v5 autoritativo e federado (GDD §14:
servidor fonte única da verdade, cliente envia apenas intenções, conexão
direta sem serviço central), mas hoje só existe um espelho local em processo:
o cliente Bevy roda o `Mundo` sozinho e o servidor é um CLI de `stdin` em
lote. Não há transporte, sessão, relógio de servidor nem snapshot
serializável — logo, duas partidas reais entre processos/máquinas distintas
não são demonstráveis, e a tese central do projeto (coordenação coletiva
comprovável) só está provada dentro de um único processo.

## Affected Users & Stakeholders

- **Users**: operador/testadores que hoje exercitam o jogo sozinhos no
  espelho local; jogadores futuros em servidores comunitários (consumidor
  nomeado pelo GDD §14.3, ainda sem instância executável).
- **Stakeholders**: SWE (autoridade de promoção/deploy e de autorizar
  networking, hoje non-goal sem autorização explícita); mantenedores do
  Núcleo (determinismo/hash como contrato); comunidade de forks
  (soberania: servidor inspecionável, sem autoridade central).

## Goals

- Demonstrar partida com **múltiplos clientes reais** contra um único
  `Mundo` autoritativo, com o servidor aceitando apenas intenções e o
  hash canônico como detector de divergência.
- Preservar o contrato atual: tick fixo de 30 Hz, ordem de fases,
  `ValidacaoComandos` com anti-replay e pinagem `--locked` do gate.
- Manter a soberania (constituição IV): servidor dedicado hospedável pela
  comunidade, conexão direta por endereço, nenhuma dependência proprietária
  nem serviço central obrigatório no caminho crítico.

## Non-Goals

- Lobby, matchmaking centralizado ou contas — o GDD §16.3/§19 os adia
  explicitamente; o MVP pede conexão direta cliente-servidor.
- NAT traversal completo, relay público ou deploy de produção (promoção e
  deploy são exclusivos do SWE).
- Partida 5v5 completa como primeira fatia — o GDD §19 a adia até haver
  servidores estáveis com latência dentro da meta; a escala do MVP é de
  2–4 jogadores (§16.1).
- Mudar regras canônicas, valores do `sim` ou o formato do hash.

## Success Metrics

- Baseline hoje (medido no inventário): 0 sockets, 0 sessões remotas,
  0 snapshots distribuídos; servidor só processa `stdin` em lote.
- Meta da primeira fatia demonstrável: N≥2 clientes em processos distintos
  enviando intenções a um servidor contínuo, com o mesmo `hash_estado`
  observável nos dois lados e cliente forjado (posição/estado prontos)
  recusado pelo servidor — critérios do GDD §16.4.
- Sem regressão: `./verify.sh` verde local e CI verde no head exato do PR
  futuro; hash do `sim` inalterado para as mesmas entradas.

## Cost of Inaction

Cada ciclo continua provando jogabilidade apenas no espelho local; os
DEFERs de HUD e de escala que dependem de peers remotos (frames reais,
latência, hospedagem comunitária) seguem sem consumidor executável, e a
promessa federada do GDD §14.3 permanece documental.

## Open Questions

- NC-1 (compatibilidade Lightyear 0.31 × Bevy 0.20.1): respondida com
  fonte na nota Lightyear (viável-com-ressalvas); o spike local de
  compilação segue `[NV]`.
- NC-2 (escopo mínimo/hosting): fechada — loopback/LAN primeiro, sendo a
  demonstração loopback = processos locais na mesma máquina (sem hosting);
  hosting público/deploy segue decisão do SWE (clarificação 1 do `decision.md`).
- NC-3 (autorização do SWE para networking): bloqueante para specify —
  o `AGENTS.md` lista networking como non-goal sem autorização explícita.
- NC-4 (identidade anti-forja): respondida com condições — identidade do
  transporte (nunca do payload), token emitido pelo operador do servidor,
  revalidação no caminho de rede, limites de taxa e replicação mínima são
  obrigatórios para servidor exposto; join público anônimo é no-go.

## Restrições nomeadas

Constituição v1.2.2 (determinismo, adaptadores/portas — rede é serviço
externo atrás de porta, soberania, verificação honesta); `AGENTS.md`
(sem `async` no código atual, pins `=`, gate `--locked`, pt-BR); ADR-004
(stack Bevy 0.20.1 + Lightyear 0.31.0, sem troca adicional de engine sem
novo ADR); GDD §14/§16.4 (autoridade, handshake versão/hash, só intenções).
