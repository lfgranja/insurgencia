# Analyze (140) - read-only

- **A1 [BAIXO]**: `ataque_forte_ticks` usa `i64` com saturação natural pela conclusão em 36; não há risco de overflow.
- **A2 [MÉDIO]**: a canalização pode ser interrompida por morte do alvo ou saída de alcance; o Fôlego debitado no início não é reembolsado — decisão de protótipo registrada em `concept.md` (Opção A).
- **A3 [BAIXO]**: o cliente Bevy continua enviando `atacar_forte` no tick da tecla; o servidor aceita o início e ignora comandos repetidos durante a canalização (ocupado).
- **A4 [BAIXO]**: o hash muda para todos os mundos; testes usam comparações relativas e o CLI recalcula o hash inicial em runtime.
- Nenhum CRITICAL/HIGH.
