# Intake - janela nunca em primeiro plano

- **Slug**: janela-segundo-plano
- **Data**: 2026-12-23
- **Origem**: exigência obrigatória do SWE: proibir de forma determinística abrir a janela do aplicativo em primeiro plano; deve abrir minimizada/background/headless, exceto quando o SWE mandar expressamente. Deve continuar abrindo para capturas, testes e computer use.

**Desvios**: rota curta declarada - escopo único (configuração de janela do cliente Bevy), autor único, sem fan-out; fontes locais (`bevy_window`/`bevy_winit` no registry e o código do cliente).

## Problema

O cliente abre a janela com foco normal por padrão; `--minimizado` era apenas convenção dos agentes (AGENTS.md), não uma guarda determinística. Nada impedia uma janela em primeiro plano roubando o foco do operador.

## Escopo desta fatia

- Modo de janela derivado dos argumentos, padrão em segundo plano, `--primeiro-plano` como único caminho de foco.
- Testes puros do helper, captura comprovando que o modo background ainda renderiza, regra no AGENTS.md.

Fora: outros apps do ecossistema, janela de ferramentas externas, computer use de terceiros.
