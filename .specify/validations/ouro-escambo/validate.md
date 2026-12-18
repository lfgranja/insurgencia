# Validate (R4) — ouro-escambo

**Estado: aprovado com ressalvas.** Aprovado para `release.md` e PR.
Ressalvas: execução de 0,5 s adaptada ao tick; Ouro por abate de PNJ é a única
fonte (equiparação PNJ ≙ Súdito inimigo); cliente ainda sem tecla/HUD de Ouro.

## Conferência contra a spec (FR-096-1..6)

- FR-096-1: campo `ouro` em `Mundo`, coberto pelo hash, isolado por mutação `[EV]`
  (teste `hash_estado_cobre_o_ouro_do_time`).
- FR-096-2: `atacar_pnj` que abate credita 12 de Ouro uma vez `[EV]`
  (teste `abate_de_pnj_credita_ouro_ao_time`).
- FR-096-3/4: `escambo_materiais`/`escambo_suprimentos` validam ponto de coleta a
  ≤3 m, Fôlego, 20 de Ouro e recarga; trocam 20 Ouro por 15 `[EV]`
  (testes de troca, saldo, alcance e recarga).
- FR-096-5: recusas tipadas; servidor valida a lista e o destino `[EV]`
  (`crates/servidor/tests/cli.rs`, 20 testes).
- FR-096-6: determinismo preservado; nenhum `HashMap` novo `[EV]` (`./verify.sh`).

## Gate do ALVO

`./verify.sh` → ALL STAGES OK, 312/312 testes; 5/5 gates Python PASS
(`sdd-completeness`: 90 specs, 0 gaps). Rollback: revert do commit.

## ACR (rodada 1)

Revisor independente (contexto limpo) sobre o diff: sem achados críticos/altos; 4 LOW
(doc deslocado, ordem débito/validação, precedência de recusa, docs de contagem).
Correções aplicadas no commit seguinte: doc do `escambo` corrigido, Ouro debitado só após
o crédito ao jogador, recarga validada antes do saldo, teste de expiração da recarga +
débito de Fôlego. Nenhum blocker determinístico pendente.
