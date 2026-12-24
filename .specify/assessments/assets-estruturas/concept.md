# Concept - opções

## Opção A - respawn da raiz quando o estado muda (recomendada)

- `modelo_barreira(pv)`/`modelo_ponte(pv)` puros na lib; a raiz guarda `EstadoModelo(&'static str)` e, se o modelo mudar, é despawnada e recriada pelo caminho vacante no frame seguinte.
- Prós: reusa o padrão cena-filha escalada + base; troca simples e determinística. Contras: um frame com respawn (custo desprezível).

## Opção B - trocar só o `WorldAssetRoot` do filho

- Exige achar o filho por componente e inserir o novo handle; mais código e mais superfície de erro para o mesmo efeito.

## Opção C - manter cilindros

- Prós: zero risco. Contras: não atende o P0.

## Recomendação

A.
