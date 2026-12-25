# Concept — opções

## Opção A (recomendada) — constante nomeada no sim + HUD derivada

- `crates/sim/src/lib.rs`: `pub const SINALIZADORES_SINCRONIA: usize = 2;` e condição `>= SINALIZADORES_SINCRONIA` em `registrar_sinalizacao_sincronia`; docs citam GDD §16.3/§16.4 e produção=3 no Módulo base não executado.
- `crates/sim/tests/simulacao.rs` e `crates/servidor/tests/rede.rs`: adaptar testes para 2 peers e adicionar casos (peer repetido, sinais espaçados, terceiro peer excedente, silenciado, pingada com 2 clientes).
- `crates/cliente/src/{lib,main}.rs`: HUD `x/2`, 2 pips, rótulo de sucesso `2/2`; rodízio solo 1↔2; remover scaffold P3 (deixa de existir papel para ele).
- `modulos/base/regras.cfg` intacto (produção=3); capturas antes/depois do HUD em venue headless descartável e mídia didática MDMV.

## Opção B — ler `required_players` de um Módulo em runtime

Exigiria parser de `regras.cfg`/configuração no `Mundo`, mudanças em contrato/manifesto/hash e execução de regras de Módulo (hoje o motor só valida/hasheia). Escopo desproporcional para alinhar o MVP; descartada. Fica como evolução futura documentada.

## Opção C — literal `2` duplicado no sim e no cliente

Funciona, mas duplica o número em dois lugares (risco de divergência já materializado com o 3); `AGENTS.md` manda referenciar constantes do sim em vez de duplicar números. Descartada.
