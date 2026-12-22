# Research: editor validar (134)

Eixo 1: contrato de CLI de verificação. Retomada da pesquisa da spec 131 (`specs/131-editor/`, fontes em `.specify/assessments/editor/research.md`):

- CLIG (https://clig.dev/, s.d.): exit codes estáveis, stdout para resultado, stderr para erros, `--json` para automação.
- Fabled, validar/embalar (https://fabled.gg/pt/docs/modules/validate-pack-inspect, s.d.): validar conteúdo, não só formato.
- OCI descriptor (https://github.com/opencontainers/image-spec/blob/main/descriptor.md, s.d.): digest declarado com algoritmo.
- JSON Schema (https://json-schema.org/, s.d.): formato semântico além da sintaxe.

## Conclusão

`validar <DIR> [--json]` sem escrita: 0 válido, 1 conteúdo inválido, 2 uso/IO; o JSON expõe id, hashes e erro.
