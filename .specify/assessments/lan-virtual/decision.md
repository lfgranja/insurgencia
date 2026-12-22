# Decision: LAN virtualizada (127)

- **Slug**: lan-virtual
- **Decided**: 2026-12-22
- **Veredito**: go
- **Go scope**: unconditional

## Scorecard

| Critério | Nota | Justificativa (1 linha) |
|---|---|---|
| Problem validity | strong | 8.4 só fechava com hardware de duas máquinas. |
| Evidence strength | strong | `unshare -rn` + veth observados nesta máquina. |
| Value vs. inaction | strong | Fecha 8.4 de forma reproduzível e sem root. |
| Feasibility / appetite fit | strong | Um script de aceite e a documentação. |
| Strategic fit | strong | Prova o caminho de rede entre pilhas isoladas. |
| Risk posture | medium | netns pode ser desabilitado em alguns kernels; o script falha com mensagem clara. |

## Handoff

- Problema: sem prova de LAN numa máquina só.
- Conceito: opção C (dois netns + veth).
- Dentro: script, roteiro, evidência (logs + captura do cliente pela veth).
- Fora: LAN física (segue manual; o script não a substitui).
- Sucesso: `CLIENTE ... convergiu=true` conectado a 10.213.0.1 e rota `dev veth1` no lado B.
- Unknowns: `ip netns` em ambientes restritos (documentado no roteiro).
