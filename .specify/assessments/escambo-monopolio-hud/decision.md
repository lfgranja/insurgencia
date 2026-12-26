# Decision — escambo e monopólio com tecla e HUD no cliente (145)

- **Verdict**: go
- **Go scope**: full para a fatia declarada (cliente: teclas `6`/`7`/`8`, handlers `solicitar_escambo_materiais`/`solicitar_escambo_suprimentos`/`solicitar_monopolio_local`, helper `posicao_ponto_coleta_mais_proximo`, validações no espelho, testes de lib, verify.sh, 6 gates Python).
- **Conditions**: nenhuma

## Handoff

- **Problema**: o `sim` já implementa `escambo_materiais`, `escambo_suprimentos` e `monopolio_local` (ciclos 096/097, em `ACOES_PERMITIDAS` e `acao_exige_destino` = true), mas o cliente não expõe nenhuma tecla nem handler para elas — restam 3 ações sem tecla/HUD no backlog do ciclo 144.
- **Conceito recomendado**: teclas `Digit6`/`Digit7`/`Digit8` (livres no esquema atual), helpers e validações no espelho local (`atualizado_invalido_escambo`, `atualizado_invalido_monopolio`), 3 handlers que agendam o comando com destino no ponto de coleta mais próximo, preservando monotônicos `seq`/`request_id` em recusa. Funções puras expostas no `cliente::lib` para teste sem window.
- **Dentro**: `crates/cliente/src/main.rs` (3 handlers + 3 registros de sistema), `crates/cliente/src/lib.rs` (3 funções puras + 9 testes), `specs/145-escambo-monopolio-hud/` (SDD), `.specify/validations/145-escambo-monopolio-hud/validate.md`, `.specify/releases/145-escambo-monopolio-hud/release.md`.
- **Fora**: alteração no `sim`, `rede`, `servidor`, `contratos`, `metricas` (lógica já existe); HUD de slots (tabela `SLOTS_ACAO` já tem 15 entradas fixas e as teclas são atalhos adicionais); capturas de tela (não há mudança de superfície de usuário além de teclas já mapeadas — `N/A — sem superfície de usuário` para este PR, salvo evidências de HUD inalterado).
- **Sucesso**: pressionar `6`/`7`/`8` com pré-requisitos atendidos agenda o comando respectivo; fora do alcance ou sem recursos não agenda e não avança monotônicos; `./verify.sh` ALL STAGES OK; 6 gates Python PASS.
- **Unknowns carregados**: CI do ALVO (`[NV]` até push do PR); execução remota do roteiro de validação (`[NV]` até CI verde no head exato).
