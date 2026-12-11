# Shape — Resiliência do Camponês

**Forma escolhida:** campo `resiliencia_ticks` (acumulador) + `VIDA_MAXIMA = 100`; `avancar_resiliencia` chamado em `fase_finish` logo após `regenerar_folego`, espelhando suas guardas (gás congela); serialização do acumulador no hash. Sem token, sem mudança de cliente (a HUD já exibe `Vida:`).

**Fallback pré-registrado:** se a suíte mostrar quebra em massa por regeneração base, o corte reduz para só-aura (≤4 m do ponto) com desvio explícito na spec — decidido pelo `analyze.md` com a contagem observada, nunca por preferência.

**Alternativas rejeitadas:** BF-004 (semântica de “partida” sem rede é ambígua; 150); Discurso Inspirador (Súditos panfletadores não existem; 144); Espalhar Rumores/Carga de Piquete (144, tocam combate/movimento); Sabotagem Estrutural (96, estrutura-alvo indefinida); Escambo (Ouro não existe no núcleo); BF-005 (depende de partidas reais); BF-013 (diagnóstico, filtro eliminatório).
