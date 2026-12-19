# Validate (R4) — rede-loopback

**Estado: aprovado.** Aprovado para `release.md` e PR.

## Conferência contra a spec (FR-100-1..8)

- FR-100-1: fronteira loopback explícita (`127.0.0.1`, endereço efêmero) na spec e no plan.
- FR-100-2: `Snapshot` mínimo e determinístico definido no plan (T001).
- FR-100-3: servidor contínuo e validação autoritativa mapeados (T002/T003).
- FR-100-4: cliente de teste com espelho e comparação de hash (T004).
- FR-100-5: divergência de hash encerra com erro explícito (T004/T005).
- FR-100-6: condições CL-7 declaradas como requisitos de desenho.
- FR-100-7: nenhum relógio/aleatoriedade novo no `sim`.
- FR-100-8: transporte Lightyear UDP (ADR-004) com a configuração de features provada no spike.

## Gates desta rodada

- 6 gates Python: PASS (ver `evidence.md`).
- Execução dos testes de aceitação: pertence ao ciclo de implementação (não há código de produto nesta entrega).

## Implementação (2026-12-19) — aprovado

- FR-100-1: servidor escuta `127.0.0.1:0` e devolve o endereço ligado; nenhuma porta pública é aberta `[EV]` (bind loopback no teste).
- FR-100-2: `Snapshot` com tick, hash, Ouro e jogadores em `BTreeMap`; ida e volta de serialização testadas `[EV]`.
- FR-100-3: servidor contínuo com validação autoritativa e teto de 4 comandos por peer por tick `[EV]`.
- FR-100-4: cliente espelho aplica os comandos replicados `[EV]`.
- FR-100-5: hash comparado por tick; divergência registrada `[EV]` (teste de convergência com 60 ticks).
- FR-100-6: identidade vem do link, sem join anônimo público; nenhuma porta fora de loopback `[EV]`.
- FR-100-7: `sim` sem relógio/aleatoriedade nova `[EV]` (nenhuma linha do sim alterada).
- FR-100-8: Lightyear UDP na configuração provada `[EV]` (`./verify.sh` com a dependência).
- Gate: `./verify.sh` ALL STAGES OK e 6 gates Python PASS `[EV]` 2026-12-19.

## Resync (2026-12-19) — aprovado

- FR-100-3/4/5 com recuperação de perda: histórico de 300 ticks no servidor, `PedirReplay` no protocolo, buffer ordenado no cliente e encerramento em divergência `[EV]` (teste com perda simulada).
- Gate: `./verify.sh` ALL STAGES OK; 6 gates Python PASS `[EV]`.

## Parcela de rede do aceite MVP §16.4 em loopback (2026-12-19) — aprovado

- Duas partidas consecutivas, uma com cliente modificado: o teste `duas_partidas_consecutivas_uma_com_cliente_modificado` roda a partida 1 com dois clientes normais e a partida 2 com um cliente modificado (ação inexistente), conferindo recusa estável, zero replicação da forja e convergência dos dois clientes `[EV]`.
- Limite declarado: em loopback; o aceite em rede real (LAN/NAT/público) segue `[NV]` e depende de autorização do SWE.

## Extensão LAN (2026-12-19) — aprovado

- FR-100-9: bind configurável exposto por `novo_em`; `novo` segue loopback `[EV]`.
- FR-100-10: dois clientes convergem conectando ao IP não-loopback da máquina `[EV]`.
- FR-100-11: rede confiável documentada; exposição pública fora `[EV]` (escopo do teste).
- Gate: `./verify.sh` ALL STAGES OK e 6 gates Python PASS `[EV]`.

## Duas máquinas de rede (2026-12-19) — aprovado

- Dois namespaces independentes com veth: servidor em 10.200.0.1, dois clientes em 10.200.0.2, 60 ticks sem divergência `[EV]`.
- Sem atalho de loopback (endereços e rotas distintos) `[EV]`.
- Limite: mesmo kernel/host físico; dois hosts reais e Firecracker seguem `[NV]`.

## Token de peer (2026-12-19) — aprovado

- Com token no servidor, a identidade só é atribuída após prova válida; dois clientes com o token convergem `[EV]`.
- Cliente com token errado recebe `autenticacao invalida` e encerra sem convergir `[EV]`.
- Sem token, o comportamento de loopback permanece (suíte existente verde) `[EV]`.

## Entrada tardia (2026-12-19) — aprovado

- FR-100-14: terceiro cliente entra com a partida em curso e recebe o histórico antes dos ticks ao vivo `[EV]`.
- FR-100-15: o espelho novo reconstrói em ordem estrita e converge no hash `[EV]` (teste com três clientes).
- Gate: `./verify.sh` ALL STAGES OK e 6 gates Python PASS `[EV]`.
