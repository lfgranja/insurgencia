# Checklist de requisitos (142)

- [x] `Ola` aceita `hash_modulo` opcional com `#[serde(default)]`
- [x] Servidor sem exigência mantém comportamento atual
- [x] Divergência/ausência recusada com código estável e sem `BemVindo`
- [x] Link recusado fica em `recusados` (ignora mensagens seguintes)
- [x] Cliente envia o hash configurado e encerra na recusa
- [x] `VERSAO_REDE` continua 2; `PROTOCOL_VERSION` intacto
- [x] Sem `unsafe`, `unwrap`/`expect` em produção; sem mudança em `sim`
- [x] R6 N/A; R4 antes de R7
