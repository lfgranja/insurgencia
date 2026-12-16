# Plan — Artesão R: Sabotagem Estrutural (089)

Assess enxuto com `Veredito: go` em
`.specify/assessments/sabotagem-estrutural/decision.md`; desenho
reverificado contra o código no ciclo 089 (moldes: barreira 048,
`atacar_no`, Fuga 068, Ferramentas 088).

1. **Sim — constantes/token**: `CUSTO_SABOTAGEM_FOLEGO=45`,
   `CUSTO_SABOTAGEM_MATERIAIS=30`, `ALCANCE_SABOTAGEM_M=5.0`,
   `TICKS_SABOTAGEM=120`, `RECARGA_SABOTAGEM_TICKS=3000`,
   `TICKS_INOPERANCIA_SABOTAGEM=240`; token ao fim de
   `ACOES_PERMITIDAS`; nível 6; silêncio bloqueia;
   `CodigoRecusa::SabotagemEmRecarga`; razões `#[expect]` 23→24 ações.
2. **Sim — estado**: `Jogador.sabotagem_recarga_ticks`,
   `sabotagem_ticks`, `sabotagem_no_alvo: Option<u64>` (literais
   0/0/None; decay de recarga em `avancar_sabotagens`); hash ao fim do
   registro do jogador (`:?` para o Option).
3. **Sim — validação**: `validar_sabotagem_estrutural(mundo, jogador,
   destino)` → destino presente e no ponto de um Nó; distância ≤5 m;
   Fôlego ≥45; Materiais ≥30; recarga zerada; Nó não convertido.
4. **Sim — aplicação**: `iniciar_sabotagem` (débito de Fôlego, recarga,
   fixa alvo, zera ticks, cota 1/tick por `BTreeSet`); `avancar_sabotagens`
   (incremento/cancelamento por alvo inválido, silêncio, morte, alcance)
   com completion: debita Materiais, aplica o dano do §6.2 (reuso do
   cálculo de `atacar_no` extraído para helper), `inativo_ticks=241`,
   sinal. `mover` e `aplicar_dano_a_jogador` cancelam a canalização.
5. **Cliente**: helper puro `rotulo_canalizacao_sabotagem(ticks) ->
   Option<String>` na lib (+ testes) para o rótulo `Sabotando: N/120`;
   sistema `solicitar_sabotagem_estrutural` (Digit1, destino = Nó mais
   próximo em alcance via helper puro existente/generalizado);
   `SLOTS_ACAO` 10→11 e `LARGURA_SLOTS_LAYOUT_PX` 848→924 com âncoras
   revisadas por execução.
6. **Testes**: integração no `sim` (completion após 120 ticks com dano
   e inoperância e sinal; cancelamento por mover, dano, silêncio,
   alvo convertido; recusas de destino/alcance/Fôlego/Materiais/
   recarga/nível; hash por campo; determinismo), lib (rótulo/canalização
   e largura), contagens do servidor (24).
7. **Evidência**: captura headless antes/depois na venue provada
   (cópia descartável, Winit off), cenário força nível 6 e agenda
   sabotagem; recorte do slot 11 e do rótulo de canalização.
