# Intake: pequena fatia jogável na rede

**Desvios:** nenhum (assessment de planejamento; 1 eixo de pesquisa local, sem spawn).

## Vozes

- **Fonte (operador)**: "Quanto falta para termos uma pequena fatia jogável?"
- **Operador**: quer uma fatia pequena mas realmente jogável, não só bancada de teste.
- **Captura (código atual, head `bce570b`)**: o cliente Bevy é jogável **solo** (`--minimizado`, `--bots`), sem dependência de rede (`cliente: bevy + sim`); a rede autoritativa existe só no crate `servidor`, com um cliente de teste (`ClienteRede`) que se move sozinho e não tem entrada interativa; o `Snapshot` transporta tick, hash, ouro e jogadores (posição, vida, fôlego, seq, request_id).

## Restate neutro

O jogo é jogável sozinho hoje; uma "pequena fatia jogável" em rede exige que o cliente jogável fale o protocolo autoritativo, envie a entrada do jogador e renderize os snapshots - capacidade que não existe no cliente.

## NEEDS CLARIFICATION

Nenhuma (o operador quer uma fatia pequena; a decisão de forma abaixo a define).
