# Research — sincronia MVP 2 peers

## Eixo único — código e norma

- GDD §16.3 (`docs/GDD - Insurgência.md:1494,1503`) fixa a redução de escala do MVP: 2 jogadores distintos em 2 placas dentro da mesma janela de 5 s; a regra de produção (3 jogadores) permanece no Módulo base.
- GDD §16.4 (`:1524-1527`) é critério de aceitação normativo (a nota vigente de 2026-12-22 em `:1543` substitui apenas a condição de vitória): dois jogadores distintos capturam; um só não captura; produção=3 não é substituída.
- `modulos/base/regras.cfg:1-7` mantém `required_players = 3`; `crates/sim/src/lib.rs` não lê regras de Módulo (só valida/confere hash em `carregar_modulo`).
- `crates/sim/src/lib.rs:2108` usa `self.sinalizadores_sincronia.len() >= 3`; `TICKS_JANELA_SINCRONIA = 150` (5 s a 30 Hz) já preserva a janela.
- Testes que dependem de 3: `crates/sim/tests/simulacao.rs` (`tres_sinais_de_sincronia_iniciam_desafio`, `jogador_silenciado_nao_sinaliza_sincronia`), `crates/servidor/tests/rede.rs` (`sincronia_exige_peers_distintos`, `entrada_pingada_aplica_gas_na_rede`), `crates/cliente/src/lib.rs` (`linha_sincronia_hud`) e `crates/cliente/src/main.rs` (medidor `0/3`, 3 pips, scaffold `P3`, rodízio 1→2→3).
- `crates/cliente` já depende de `insurgencia-sim`; a constante pode ser fonte única sem novo acoplamento.
- `hash_estado` já cobre o estado de sincronia; mudar o limiar altera transições/hashes de cenários com ≥2 sinais (esperado), sem golden hashes fixos nos testes.
- Specs 060/108/109 e mídias antigas registram o limiar 3; são histórico e não serão reescritos.

## Conclusão

Adicionar `SINALIZADORES_SINCRONIA: usize = 2` no `sim`, usá-lo na condição e no cliente (HUD/pips/rodízio), adaptar testes e remover o scaffold P3; manter `modulos/base/regras.cfg` intacto e declarar que produção=3 não é executada pelo motor.
