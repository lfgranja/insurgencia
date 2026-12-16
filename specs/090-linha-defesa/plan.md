# Plan — Guerreiro R: Linha de Defesa (090)

Assess enxuto com `Veredito: go` em
`.specify/assessments/linha-defesa/decision.md`; desenho reverificado
contra o código no ciclo 090 (moldes: Barreira, Carga 087, rota única
de dano, marcadores dinâmicos do cliente).

1. **Sim — constantes/token**: `CUSTO_LINHA_DEFESA_FOLEGO=45`,
   `CUSTO_LINHA_DEFESA_MATERIAIS=15`, `ALCANCE_LINHA_DEFESA_M=8.0`,
   `TICKS_DURACAO_LINHA_DEFESA=240`,
   `RECARGA_LINHA_DEFESA_TICKS=3150`, `RAIO_RESISTENCIA_LINHA_M=8.0`,
   `REDUCAO_LINHA_DEFESA_PERCENT=20`; token ao fim de
   `ACOES_PERMITIDAS`; nível 6; silêncio bloqueia;
   `CodigoRecusa::LinhaDefesaEmRecarga` e `CaminhoBloqueado`; razões
   `#[expect]` 24→25 ações.
2. **Sim — estado**: `LinhaDefesa` + `linhas_defesa`/`proximo_linha_defesa_id`
   no `Mundo`; `Jogador.linha_defesa_recarga_ticks` (literal 0; decay
   em `avancar_linhas_defesa`, chamada após `avancar_sabotagens`);
   `serializar_linhas_defesa` no hash.
3. **Sim — validação**: `validar_linha_defesa(mundo, jogador, destino)`
   → destino presente e finito; distância ≤8 m e >0; Fôlego;
   Materiais; recarga. `mover`: após o limite, recusa
   `CaminhoBloqueado` se o segmento cruzar linha ativa.
4. **Sim — aplicação**: `aplicar_linha_defesa` (cota 1/tick, débito,
   recarga, cria linha com id monotônico, lado protegido, sinal);
   `avancar_linhas_defesa` (expiração por ticks).
5. **Sim — resistência**: em `aplicar_dano_a_jogador`, calcular
   `reducao = 20%` se houver linha ativa do dono de mesma equipe com a
   vítima no lado protegido e ≤8 m; aplicar antes do escudo.
6. **Lib/cliente**: helper puro `segmentos_se_cruzam` na lib (+ testes
   de borda: cruzar, tocar extremo, paralelos, sem cruzamento) e
   `lado_do_segmento`; main: `Digit2` com `destino_linha_defesa`
   (reuso do helper de direção do 087), slot 12, rótulo do feed,
   marcador da linha (entidade por id com `Cuboid` fino, reconciliada
   como os marcadores 101–104).
7. **Testes**: integração no `sim` (criação/duração/expiração e hash;
   bloqueio de cruzamento e aceite sem cruzamento; resistência só
   lado/equipe/raio; guardas; determinismo), lib (interseção/lado),
   contagens do servidor (25).
