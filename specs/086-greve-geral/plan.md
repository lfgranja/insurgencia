# Plan — Agitador R: Greve Geral (086)

Assess enxuto com `go` em `.specify/assessments/greve-geral/decision.md`;
desenho reverificado contra o código no ciclo 086.

1. **Sim — constantes/token**: `CUSTO_GREVE=45`, `ALCANCE_GREVE_M=25`,
   `RECARGA_GREVE_TICKS=3600`, `TICKS_INOPERANTE=180`, `TICKS_REVELADO=240`;
   token ao fim de `ACOES_PERMITIDAS`; nível 6; silêncio bloqueia;
   `CodigoRecusa::GreveEmRecarga`; razões `#[expect]` 20→21 ações.
2. **Sim — estado**: `Jogador.greve_recarga_ticks`+`revelado_ticks`
   (init 0; decay em `avancar_fuga_sombras`), `Pnj.inoperante_ticks`
   (2 literais; decay em `avancar_analises_materialistas`),
   `Armadilha.inoperante_ticks` (literal da aplicação); hash ao fim dos
   três registros.
3. **Sim — aplicação**: `aplicar_greve_geral` (molde rumores+vandalismo:
   destino≤25m, Fôlego, recarga, não-silenciado → cota 1/tick → debita,
   recarga/revelado, atribui 180 a PNJs ativos/armadilhas, sinal
   `greve_geral:<peer>`); quebra invisibilidade; despacho em
   `fase_skills`; `validar_greve_geral` destino→Fôlego→recarga.
4. **Freeze**: `fase_ataque_pnjs` pula antes de incrementar cadência se
   inoperante; `avancar_armadilhas` decrementa só `inoperante_ticks`
   das armadilhas inoperantes (resto congelado), decays de jogador intactos.
5. **Cliente**: `solicitar_greve_geral` (tecla `U`, alvo = PNJ mais
   próximo ≤25m via helper generalizado); 8º slot `("U","Greve")` +
   recarga; `LARGURA_SLOTS_LAYOUT_PX 596→680`; rótulo `greve_geral` no
   feed; helper puro de visibilidade no minimapa (`revelado>0 ||
   invisivel==0`) aplicado aos pontos remotos.
6. **Servidor**: diff zero (contagens 21/17 nos testes).
7. **Testes**: integração no `sim` (guardas/congelamentos/retomada/hash)
   + lib do cliente (rótulo/helper/âncora 680); captura headless.
