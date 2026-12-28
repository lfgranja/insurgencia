# Plano — Feature 145: Escambo e Monopólio com tecla e HUD no cliente

**Ordem SDD:** specify → clarify → plan → checklist → review → tasks → analyze → implement → converge → validate → release

## Itens (peso padrão 1)

1. P1 — Criar handlers `solicitar_escambo_materiais` (tecla `6`), `solicitar_escambo_suprimentos` (tecla `7`), `solicitar_monopolio_local` (tecla `8`) no cliente, com validação no espelho local (recursos, alcance, recarga, nível para monopólio).
2. P1 — Registrar os 3 novos sistemas em `Update` (`add_systems`).
3. P1 — Adicionar helper `posicao_ponto_coleta_mais_proximo` (equivalente a `posicao_no_mais_proximo` para pontos de coleta).
4. P1 — Testes de unidade no `cliente` lib: tecla agenda comando correto com destino; recusa não avança `seq`/`request_id`.
5. P1 — `./verify.sh` ALL STAGES OK + 6 gates Python PASS.

## DoD (obrigatória antes de executar)

- Comportamento final: teclas `6`/`7`/`8` agendam `escambo_materiais`/`escambo_suprimentos`/`monopolio_local`.
- Consumidor nomeado: jogador local no cliente Bevy (solo/bots/servidor).
- Comando que prova: `cargo nextest run -p insurgencia-cliente --lib` + `./verify.sh`.
- Item do backlog que fecha: gap de interface das 3 ações sem tecla/HUD (restante do backlog do ciclo 144).
