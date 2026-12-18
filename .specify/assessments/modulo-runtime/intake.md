# Intake — modulo-runtime

- **Demanda**: item do backlog "[NV] Módulos externos carregáveis em runtime" —
  o servidor deve carregar um Módulo externo (`module.json` + arquivo de
  regras) de um diretório, validando contrato, versão de protocolo e hash.
- **Consumidor**: servidor headless (`--ticks N --modulo DIR`) e o núcleo
  (`sim::carregar_modulo`) como biblioteca.
- **Evidência**: validadores do manifesto da spec 011 (`conferir`,
  `ErroCompatibilidade`), `modulos/exemplo` versionado e válido, mensagens
  estáveis já testadas na CLI do servidor.
- **Fora do escopo**: executar regras do Módulo no motor, assets, assinatura,
  cliente, rede real (segue `needs-clarification`).
