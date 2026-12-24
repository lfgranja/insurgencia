# Checklist de requisitos (141)

- [x] Identidade do link exposta sem confiar em payload
- [x] Recurso `PeerLocal` default 1 no solo
- [x] `sincronizar_rede` atualiza o id atribuído (>0)
- [x] Usos de `PEER_ID` migrados (sem sobras)
- [x] Helpers puros recebem `peer_id` explícito
- [x] Nenhuma mudança em `sim`/contratos/GDD/ADR/CI
- [x] Sem estado global mutável, sem `unsafe`, sem `unwrap` em produção
- [x] R6 N/A; R4 antes de R7
