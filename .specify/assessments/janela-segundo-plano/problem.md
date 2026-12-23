# Problem - a janela pode roubar foco

- **Comportamento atual**: `insurgencia-cliente` abre uma janela normal com foco (só `--minimizado` a escondia, por convenção).
- **Comportamento esperado**: abrir sempre em segundo plano (minimizada, sem foco, `AlwaysOnBottom`), mantendo captura/teste/computer use; primeiro plano só com `--primeiro-plano` e ordem expressa do SWE.
- **Preservado**: todas as teclas, HUD, sim, rede, `--captura`, `--bots`, `--servidor` e o hash.
- **Consumidor**: o SWE trabalhando na mesma máquina e qualquer agente que rode o cliente.
- **Sucesso observável**: execução padrão imprime `JANELA minimizada=true focada=false` e ainda grava a captura; teste puro prova que nenhum outro argumento habilita foco.
