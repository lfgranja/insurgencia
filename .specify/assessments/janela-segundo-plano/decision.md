# Decision - janela em segundo plano

- **Verdict**: go
- **Go scope**: full para a fatia declarada
- **Conditions**: nenhuma

## Handoff

- **Problema**: a janela em primeiro plano não era proibida de forma determinística.
- **Conceito recomendado**: Opção A - padrão minimizado/sem foco/AlwaysOnBottom, `--primeiro-plano` explícito.
- **Dentro**: cliente Bevy, helper puro, testes, captura de prova, regra no AGENTS.md.
- **Fora**: outros aplicativos e computer use de terceiros.
- **Sucesso**: teste do helper, log `JANELA minimizada=true focada=false`, captura real e `./verify.sh` verde.
- **Unknowns carregados**: eficácia do não-foco no X11/Wayland depende do winit/compositor - mitigada por minimizar e `AlwaysOnBottom`; residual `[NV]`.
