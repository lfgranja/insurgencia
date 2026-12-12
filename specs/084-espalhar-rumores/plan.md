# Plan — Agitador E: Espalhar Rumores (084)

Assess enxuto com `go` em `.specify/assessments/espalhar-rumores/decision.md`;
desenho reverificado contra o código no ciclo 084 (molde integral da
`analise_materialista`).

1. **Sim — constantes/token**: `CUSTO_RUMORES=30`, `ALCANCE_RUMORES_M=10`,
   `RAIO_RUMORES_M=5`, `TICKS_RUMORES=120`, `TICKS_RUMORES_ELITE=60`,
   `RECARGA_RUMORES_TICKS=480`; token ao fim de `ACOES_PERMITIDAS`;
   nível 3 no braço existente; `CodigoRecusa::RumoresEmRecarga`.
2. **Sim — estado**: `Jogador.rumores_recarga_ticks`,
   `Pnj.confuso_ticks` + `Pnj.elite` (default false em `adicionar_pnj`);
   serialização ao fim dos registros de jogador/PNJ no hash.
3. **Sim — aplicação**: `aplicar_espalhar_rumores` (molde análise: guardas
   destino/alcance/fôlego/recarga/≥1 PNJ ativo na área → cota 1/tick →
   debita + atribui 120/60); despacho em `fase_skills` (quebra invisível
   como as demais instantâneas); decay junto a marcas/recargas em
   `avancar_analises_materialistas`; ramo confuso em `fase_ataque_pnjs`
   (vizinho ativo mais próximo ≤2m, dano via `aplicar_dano_a_pnj`, sem
   fallback para jogador). `validar_espalhar_rumores` na ordem
   destino→fôlego→recarga, chamado em `ValidacaoComandos::validar`.
4. **Cliente**: `solicitar_espalhar_rumores` (tecla Z, alvo = PNJ ativo
   mais próximo ≤10m, molde `posicao_analise_materialista`); 7º slot
   `("Z","Rumores")` em `SLOTS_ACAO` e `LARGURA_SLOTS_LAYOUT_PX 512→596`.
5. **Servidor**: diff zero (token entra pela lista; destino exigido pelo
   default de `acao_exige_destino`).
6. **Testes**: integração no `sim` (molde dos testes de análise) +
   regressões alavancas/bots; captura headless com `--bots`.
