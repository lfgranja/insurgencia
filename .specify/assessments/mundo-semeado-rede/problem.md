# Problem: mundo semeado na rede (104)

A fatia de rede autoritativa valida comandos e replica snapshots sobre um mundo vazio (`Mundo::new()`). Critérios do §16.4 que dependem de ilhas, alavancas ou Nós não podem ser exercitados de forma não vazia - o aceite de captura forjada do ciclo 103 teve de registrar a limitação "guarda estrutural, não prova".

Quem sente: o aceite do MVP e qualquer avaliador que tente reproduzir os critérios pela rede em vez do sim local.
