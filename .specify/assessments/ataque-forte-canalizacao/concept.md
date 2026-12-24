# Concept — opções

## Opção A (recomendada) — canalização automática por tick + recarga

- `TICKS_CANALIZACAO_ATAQUE_FORTE = 36` (1,2 s a 30 Hz) e `RECARGA_ATAQUE_FORTE_TICKS = 180` (6 s).
- Campos em `Jogador`: `ataque_forte_ticks`, `ataque_forte_alvo`, `ataque_forte_recarga_ticks`.
- `avancar_ataques_fortes` decrementa recarga e avança canalizações antes de `fase_skills`; ao completar aplica `DANO_ATAQUE`, marca combate, liga a recarga e limpa a canalização.
- `mover` cancela a canalização; alvo morto/fora de alcance também.
- `validar_ataque_forte` recusa com `CodigoRecusa::AtaqueForteEmRecarga` durante a recarga.
- O Fôlego (30) é debitado no início da canalização e **não é reembolsado** se a canalização for cancelada por movimento, dano, morte ou alvo inválido (decisão de protótipo, `[HIPÓTESE]`).
- Dano no atacante, morte do atacante ou do alvo, alvo fora de alcance e partida encerrada cancelam a canalização.

## Opção B — canalização por comandos repetidos

Cada tick exige novo comando `atacar_forte`; mais simples, porém muda a semântica de aceite e exige reenvio do cliente (a fila de rede já encaminha teclas, mas não é garantido em perda de pacote). Descartada.

## Opção C — só recarga, sem canalização

Não cumpre a letra do GDD. Descartada.
