# Decision - assets do mundo

- **Verdict**: go
- **Go scope**: full para a fatia declarada (nó, alavanca, ponto)
- **Conditions**: nenhuma

## Handoff

- **Problema**: props do mundo existem como asset e são desenhados como primitivas.
- **Conceito recomendado**: Opção A, reusando `spawnear_modelo` da spec 136 e generalizando a escala por altura real do modelo.
- **Dentro**: `MarcadorNo`, `MarcadorAlavanca`, `MarcadorPonto`.
- **Fora**: estruturas com estado (`Barreira`/`Ponte`), texturas, áudio, UI.
- **Sucesso**: modelos na cena, captura real versionada e `./verify.sh` verde.
- **Unknowns carregados**: escala fina por prop - validada pela captura.
