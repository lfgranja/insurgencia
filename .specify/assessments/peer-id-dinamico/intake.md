# Intake — PEER_ID dinâmico no cliente conectado

**Slug**: peer-id-dinamico · **Data**: 2026-12-24 · **Sessão**: `INSURGENCIA - peer id dinamico`
**Desvios**: rota curta (correção de integração cliente-rede, autor único, sem fan-out): 1 eixo sequencial, define compacto, shape mínimo com ≥2 opções, decide integral.

## Fonte

- ROADMAP (nota de 2026-12-22, ressalva ii): `crates/cliente` fixa `PEER_ID = 1` — quebra câmera/HUD/movimento da 2ª janela gráfica e trava `Espaço`/sincronia na 3ª pressão em 2 peers.
- `crates/rede/src/rede.rs`: o servidor atribui `peer_id` pelo link (`proximo_id += 1`) e envia `MensagemServidor::BemVindo { id }`; `EstadoCliente.id` guarda a identidade.
- Nenhuma regra canônica é alterada; GDD, ADRs, contratos e `sim` ficam intactos.
