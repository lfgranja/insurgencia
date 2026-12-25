# Decision — sincronia cooperativa do MVP com 2 peers

- **Verdict**: go
- **Go scope**: full para a fatia declarada (sim + testes + cliente/HUD + evidências)
- **Conditions**: nenhuma

## Handoff

- **Problema**: `sim` inicia sincronia só com 3 peers e o cliente exibe `x/3`, 3 pips e scaffold P3; GDD §16.3/§16.4 fixa 2 no MVP (produção=3 no Módulo base).
- **Conceito recomendado**: Opção A — `SINALIZADORES_SINCRONIA = 2` no sim, HUD/pips/rodízio derivados, testes adaptados, capturas reais antes/depois.
- **Dentro**: `crates/sim/src/lib.rs`, `crates/sim/tests/simulacao.rs`, `crates/servidor/tests/rede.rs`, `crates/cliente/src/{lib,main}.rs`, artefatos SDD 144, mídia MDMV, `docs/evidencias/ciclo-144-sincronia-mvp/`.
- **Fora**: `modulos/base/regras.cfg` (produção=3 intacto), execução de regras de Módulo, protocolo de rede, contratos, GDD/ADR/CI, LAN física/2 janelas humanas, as 9 ações sem tecla/HUD.
- **Sucesso**: 2 peers distintos iniciam em 5 s (sim/rede); 1 peer repetindo e 3º excedente não iniciam novo desafio; entrada escalonada continua aplicando gás; HUD mostra `x/2` com 2 pips; rodízio solo 1↔2; `./verify.sh` ALL STAGES OK; CI verde no head exato; capturas antes/depois e mídias versionadas.
- **Unknowns carregados**: execução das capturas headless na cópia descartável (receita registrada; `[NV]` até executar) e LAN física em 2 máquinas (`[NV]`).
