# Problem: editor de conteúdo (131)

Sem ferramenta de autoria, criar ou alterar um Módulo exige editar `module.json` à mão e recalcular `content_hash`/`content_bytes` com `sha256sum`, com risco de selo divergente descoberto só na carga pelo servidor.
