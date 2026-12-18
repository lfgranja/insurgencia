# Spec — Módulos externos em runtime (095)

- **Feature**: 095-modulo-runtime
- **Tipo**: IMPLEMENTAÇÃO (backlog "[NV] Módulos externos carregáveis em runtime"; herda o trabalho iniciado por uma sessão anterior, assumido após confirmação de posse pelo SWE em 2026-12-18)
- **Base**: `origin/dev` @ `2078c60` (094 mergeado)
- **Preservado**: nenhuma ação existente muda; o servidor continua aceitando `--ticks N` sozinho

## Requisitos

- **FR-095-1 — Contrato do Módulo**: `contratos::manifesto::ModuloExterno`
  (subconjunto tipado de `module.json`: `contract_version`, `module_id`,
  `display_name`, `protocol_version: u8`, `content_hash`,
  `content_files`, `rules`) e `validar_modulo(json)`, que recusa objeto
  não-JSON, campo ausente ou tipo incompatível com
  `ErroCompatibilidade::ManifestoInvalido` (sem I/O).
- **FR-095-2 — Conferência de compatibilidade**:
  `conferir_modulo(json, versao_local, hash_regras)` recusa, nesta ordem:
  formato (`ManifestoInvalido`), versão de protocolo divergente
  (`VersaoProtocoloDivergente`), hash não hexadecimal de 64 caracteres
  (`ManifestoInvalido`), regras ausentes (`RegrasAusentes`) e hash
  divergente (`HashModuloDivergente`) — mesma ordem da spec 011.
- **FR-095-3 — Carga no núcleo**: `sim::carregar_modulo(module_json,
  ler_regras)` mantém o `sim` puro (o I/O vem por closure), calcula o
  SHA-256 do arquivo de regras e devolve `ErroModulo`
  (`Leitura { arquivo, fonte }` ou `Compatibilidade(..)`);
  `codigo_erro_modulo` expõe o código literal estável da fronteira CLI.
- **FR-095-4 — Servidor**: forma aceita `--ticks N [--modulo DIR]`
  (nesta ordem); com `--modulo`, lê `module.json` e o arquivo de regras
  do diretório, valida pelo núcleo e imprime o relatório estável em
  stderr (`modulo: <id> contrato=<v> protocolo=<p> arquivos=<n> hash=ok`);
  diretório inválido encerra com exit 2 e mensagem estável.

## Fora do escopo

Carregar regras executáveis do Módulo no motor (o protótipo valida o
contrato e o hash, mas as regras continuam canônicas do Núcleo);
validação de assets/mapa/personagens além da presença em `content_files`;
assinatura do Módulo; Ouro/itens; cliente (sem mudança visível); rede
real.
