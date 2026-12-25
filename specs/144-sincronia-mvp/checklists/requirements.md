# Checklist de requisitos (144)

- [x] GDD §16.3/§16.4 citados (MVP 2 peers; produção 3 permanece no Módulo base)
- [x] `SINALIZADORES_SINCRONIA = 2` no `sim`, usado na condição e no cliente
- [x] Janela de 5 s (`TICKS_JANELA_SINCRONIA = 150`) preservada
- [x] Testes do sim: 2 iniciam, repetido não, espaçado inicia, terceiro não cria 2º, silenciado não sinaliza
- [x] Testes de rede: 2 peers, terceiro excedente, 1 peer, pingada com gás
- [x] HUD `x/2`, 2 pips, sucesso `2/2`; rodízio solo 1↔2; P3 removido
- [x] Capturas reais antes/depois em venue headless (sem janela do operador)
- [x] Sem `unsafe`/`unwrap`/`expect` em produção; `sim`/contratos/protocolo limitados ao escopo
- [x] R6 N/A; R4 antes de R7; mídia MDMV versionada
