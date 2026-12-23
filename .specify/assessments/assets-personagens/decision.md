# Decision - aplicação dos assets de personagem

- **Verdict**: go
- **Go scope**: full para a fatia declarada (avatar, PNJ, súdito)
- **Conditions**: nenhuma

## Handoff

- **Problema**: os GLB de personagem existem e são licenciados, mas o cliente não os consome.
- **Conceito recomendado**: Opção A - `WorldAssetRoot` do GLB como filho do marcador sincronizado, com base colorida e escala derivada de 1,85 m.
- **Dentro de escopo**: avatar pela `Funcao`, PNJ comum/elite e súdito.
- **Fora de escopo**: prédios/barreiras/pontes, texturas, áudio, UI e override de material no corpo.
- **Sucesso**: modelos na cena, captura real versionada e `./verify.sh` verde.
- **Unknowns carregados**: escala fina e aparência do rig - validados pela captura.
