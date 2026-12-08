# Spec 066 — Hash canônico na HUD do cliente

## Contexto

O núcleo determinístico (`insurgencia-sim`) expõe `Mundo::hash_estado`, um SHA-256
canônico do estado. A CLI (`insurgencia-servidor`) já imprime
`<tick>\t<sha256>` a cada avanço, mas o cliente Bevy — o único consumidor visual
do espelho — não mostra nenhum identificador de estado. Sem ele, comparar o
espelho local com o hash da CLI exige inspeção manual e ferramentas externas.

## Objetivo

Exibir na HUD do cliente um prefixo curto do hash canônico do espelho local
(`Simulacao(Mundo)`), para conferência visual de determinismo entre a sessão
jogável e a CLI headless.

## Requisitos funcionais

- FR-066.1 — A HUD exibe uma linha `Hash: <12 primeiros caracteres hex>`.
- FR-066.2 — O prefixo é derivado de `Mundo::hash_estado()` do espelho local, não
  de um contador ou de estado paralelo.
- FR-066.3 — O helper de recorte é puro e testável sem a Bevy.

## Critérios de aceite

- CA-066.1 — `hash_curto` devolve no máximo 12 caracteres e não falha em entradas
  curtas ou vazias.
- CA-066.2 — `texto_hud` inclui a linha `Hash:` com o prefixo calculado.
- CA-066.3 — `cargo check -p insurgencia-cliente --all-targets` e
  `cargo test -p insurgencia-cliente --lib` passam.

## Fora de escopo

- Alterar o formato do hash ou o que ele cobre (isso mudaria hashes dourados).
- Exibir o hash completo ou comandos de cópia/exportação na HUD.
- Qualquer mudança no servidor ou na simulação.
