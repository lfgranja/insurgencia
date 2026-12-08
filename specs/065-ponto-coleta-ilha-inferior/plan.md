# Plan — Ponto de coleta da Ilha Inferior

- Adicionar `PontoDeColeta` em `Mundo` com `BTreeMap<u64, PontoDeColeta>`.
- Constantes em `sim/src/lib.rs`.
- `fase_skills` branch para `coletar_ponto` (canalização + crédito).
- `avancar_pontos_coleta` chamado em `avancar_tick`.
- Validação em `ValidacaoComandos::validar`.
- Cliente: sistema `solicitar_coleta_ponto` (tecla `J`), HUD `Ponto: …`.
- Hash: serializar `pontos_coleta`.
- Testes: 9 novos em `simulacao.rs` + contagens 17/15.
