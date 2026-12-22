# Test roadmap - lan-virtual (127)

- **Escopo**: prova de LAN entre duas pilhas de rede isoladas numa máquina.
- **Pré-condições**: `unshare -rmn` permitido, iproute2, binários de exemplo buildados.
- **Passos**:
  1. `scripts/aceite/lan_virtual.sh`
  2. Captura do cliente jogável pela veth com `--captura`.
  3. `./verify.sh` no CI do ALVO.
- **Superfícies**: `scripts/aceite/lan_virtual.sh`, `docs/ROTEIRO-TESTE-REDE.md`, `docs/evidencias/ciclo-127-lan/`.
- **Automatização**: 1 script determinístico; a captura visual é inspeção.
- **Rollback**: reverter o commit (documentação e script).
