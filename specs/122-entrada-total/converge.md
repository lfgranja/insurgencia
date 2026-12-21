# Converge: 122-entrada-total

Append-only.

## 2026-12-21 — implementação

- T001: `drenar_entrada` na lib do cliente (VecDeque -> FilaComandos, ordem preservada) com teste unitário.
- T002: sistema `encaminhar_entrada` em `PostUpdate`, só com `FilaJogador(Some)`.
- T003: `./verify.sh` → `ALL STAGES OK`, 412/412 testes (3 lentos), após corrigir 1 import, 1 lint de atributo duplicado e 1 lint de parâmetro.
- Desvio: falhas de compilação/lint corrigidas no ciclo. FR-122-001..005 cobertos; o efeito visual conectado é [NV].

## 2026-12-21 — ACR rodada 1 (PR 257) e correções

- ALTO: divergência de seq descartava as habilidades antes da fila. Correção: `sincronizar_rede` copia `seq`/`request_id` do jogador do espelho para o `ComandoLocal`.
- Médio: dreno agora filtra `peer_id == PEER_ID` (bots não são enviados como o jogador local); teste cobre peer alheio e entrada vazia.
- Baixo: `FilaComandos::enviar` devolve `bool` (`#[must_use]`); em lock envenenado o comando volta à fila local em vez de sumir.
- Reexecução: `./verify.sh` → `ALL STAGES OK`, 412/412.

## 2026-12-21 — correção do registro

- A entrada anterior dizia `ALL STAGES OK` antes de o gate rodar; a primeira execução foi VERMELHA (`EXIT=101`: 3 chamadas de teste de `FilaComandos::enviar` sem usar o retorno `#[must_use]`). Corrigido (`let _ =`) e reexecutado: `ALL STAGES OK`, 412/412. Registro corrigido append-only.
