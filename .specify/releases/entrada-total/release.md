# Release R7 — entrada-total

**SemVer:** MINOR no changelog local deste release (nova função pública na lib do cliente); não há arquivo de changelog versionado. As versões dos pacotes permanecem `0.1.0`.

**Data:** 2026-12-21

## Changelog

- `insurgencia_cliente::drenar_entrada`: transfere os comandos pendentes do mundo local para a `FilaComandos`, preservando a ordem.
- Cliente: sistema `encaminhar_entrada` (`PostUpdate`) drena toda a entrada local para a rede no modo conectado.
- Teste unitário da função.

## Rastreabilidade

- FR-122-001..005, T001–T002. Fase 3 do assess `fatia-jogavel-rede`. R6: não executada (ratificada, mas não executável sem adaptador).

## Rollback

Reverter os commits: o sistema some e nada mais muda.

## Limitação

O efeito visual conectado das habilidades é [NV] sem venue de captura.
