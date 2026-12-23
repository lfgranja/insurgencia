# Concept - opções

## Opção A - padrão em segundo plano + `--primeiro-plano` explícito (recomendada)

- `configuracao_janela(args)` pura: `focada = --primeiro-plano && !--minimizado`; `minimizada = !focada`.
- Aplicação: `Window { focused, window_level }` na criação + `set_minimized(true)` no startup.
- Prós: determinístico, testável sem janela, captura continua funcionando. Contras: o jogador humano precisa passar `--primeiro-plano`.

## Opção B - manter só a convenção documentada

- Prós: zero mudança. Contras: não é determinística; o SWE pediu garantia, não convenção.

## Opção C - ocultar a janela (`visible=false`)

- Prós: nunca aparece. Contras: a captura lê o render target da janela; sem superfície visível o readback deixa de ser confiável - viola "deve continuar abrindo para capturas".

## Recomendação

A.
