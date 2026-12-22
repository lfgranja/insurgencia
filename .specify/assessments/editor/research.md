# Research: editor de conteúdo (131)

Eixo 1: ferramentas de autoria/validação de Módulos de conteúdo (pesquisa web EN/PT/ES, 2026-12-22).

## Evidência primária (título + URL + data)

- Fabled, "Validar, embalar e inspecionar": https://fabled.gg/pt/docs/modules/validate-pack-inspect (s.d.).
- IETF, RFC 8785 (JCS): https://www.rfc-editor.org/rfc/rfc8785 (2020-06).
- Open Containers Initiative, "Descriptor": https://github.com/opencontainers/image-spec/blob/main/descriptor.md (s.d.).
- CLIG, Command Line Interface Guidelines: https://clig.dev/ (s.d.).
- JSON Schema: https://json-schema.org/ (s.d.).
- OpenWarcraft3, "Map (W3M/W3X)": https://corepunch.github.io/open-realm/games/warcraft-3/file-formats/map (s.d.).
- W3C, "Subresource Integrity": https://www.w3.org/TR/SRI/ (s.d.).
- Godot, "Plugins de importação" (pt-BR): https://docs.godotengine.org/pt-br/4.x/tutorials/plugins/editor/import_plugins.html (s.d.).

## O que a evidência sustenta

- Ferramentas de Módulo validam na criação, canonicalizam antes de hashear e declaram o algoritmo do digest; hash de bytes exatos é o modelo do OCI/npm; um selo dentro do próprio arquivo selado é circular (campo excluído ou sidecar).
- Exit codes estáveis (0 ok / 1 conteúdo / 2 uso), erros em stderr e caminhos contidos no diretório do Módulo são práticas recomendadas (CLIG, Fabled).
- Sem assinatura/PKI no slice mínimo: o selo é digest, não assinatura.

## Cobertura e lacunas

- EN/PT/ES; sem doc oficial completa do World Editor (especificações comunitárias do formato w3x); ferramentas não executadas nesta pesquisa.

## Conclusão para a decisão

Fatia mínima: `novo` (gera manifesto válido e selado) e `selar` (recalcula hash/bytes do arquivo de regras, confere pelo contrato e grava em ordem canônica), reusando 100% do contrato existente. `validar --json`, JCS e assinatura ficam para fatias futuras.
