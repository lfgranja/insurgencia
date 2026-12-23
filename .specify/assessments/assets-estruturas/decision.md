# Decision - estruturas 3D com estado

- **Verdict**: go
- **Go scope**: full para a fatia declarada (barreira e ponte)
- **Conditions**: nenhuma

## Handoff

- **Problema**: estruturas sem expressão visual de estado.
- **Conceito recomendado**: A - helpers puros PV → modelo, respawn da raiz ao mudar o estado.
- **Dentro**: `Barreira` e `Ponte`.
- **Fora**: texturas, áudio, UI, demais estruturas.
- **Sucesso**: helpers testados, captura real, `./verify.sh` verde.
- **Unknowns carregados**: limiares de PV são `[HIPÓTESE]` visual - documentados, não cânone.
