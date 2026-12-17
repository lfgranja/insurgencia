# Plan — Intelectual Q: Discurso Inspirador (092)

Assess enxuto com `Veredito: go` em
`.specify/assessments/discurso-inspirador/decision.md`; desenho
reverificado contra o código no ciclo 092 (moldes: Ferramentas 088,
Fileira 091, Propaganda de Nó, Greve 086).

1. **Sim — constantes/token**: `CUSTO_DISCURSO_FOLEGO=25`,
   `ALCANCE_DISCURSO_M=8.0`, `TICKS_MORAL=120`,
   `RECARGA_DISCURSO_TICKS=240`, `FATOR_MORAL_MOVIMENTO=1.2`; token ao
   fim de `ACOES_PERMITIDAS`; nível 1 (sem entrada no mapa Q/W/E/R);
   silêncio bloqueia; `CodigoRecusa::DiscursoEmRecarga`; razões
   `#[expect]` 25→26 ações.
2. **Sim — estado**: `Jogador.discurso_recarga_ticks` e
   `Jogador.moral_ticks`; `Sudito.moral_ticks` (literais 0); decay em
   `avancar_discurso` (chamada após `avancar_linhas_defesa` em
   `avancar_tick`); hash ao fim dos registros de jogador e de Súdito.
3. **Sim — aplicação**: `aplicar_discurso_inspirador` (molde sem
   destino: Fôlego, recarga → cota 1/tick `BTreeSet` → debita, recarga =
   240, atribui moral a si e a aliados em alcance, atribui moral aos
   Súditos em alcance, sinal); despacho em `fase_skills`;
   `validar_discurso_inspirador` Fôlego→recarga por `ValidacaoComandos`.
4. **Sim — movimento**: no ramo `mover` da validação, multiplicar o
   limite existente por `FATOR_MORAL_MOVIMENTO` quando `moral_ticks > 0`
   (após lentidão/Familiaridade).
5. **Sim — Súditos**: `avancar_moral_suditos` no tick: para cada Súdito
   com `moral_ticks > 0`, `propaganda_ticks += 1` (extra; não converte
   sozinho — a conversão continua pela regra existente de limiar).
6. **Cliente**: tecla `Digit3`, sistema `solicitar_discurso_inspirador`
   (sem destino), 13º slot `3 Discurso`, fileira de 13 slots com
   constantes recalibradas (compacto 56/4/792; normal 76/8/1100),
   fonte compacta 13px, rótulo do feed na lib (+ testes).
7. **Testes**: integração no `sim` (moral atribuído só a aliados em
   alcance e não fora; movimento ×1,2 e expiração; Súdito com
   propaganda acelerada; recusas Fôlego/recarga/nível; hash por campo;
   determinismo), lib (rótulos e âncoras da fileira de 13), contagens do
   servidor (26/20).
