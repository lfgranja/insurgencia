# Converge — 090-linha-defesa (append-only)

## 2026-12-16 — 1ª entrada (Guerreiro R: Linha de Defesa)

- Token `linha_defesa` no `sim` (24→25): destino a ≤8 m e ≠origem, 45 de
  Fôlego + 15 Materiais (débito imediato), recarga 3150t, nível 6,
  bloqueada por silêncio, recusas `LinhaDefesaEmRecarga` (nova) e
  `CaminhoBloqueado` (nova); razões `#[expect]` atualizadas para 25 ações.
- `LinhaDefesa { id, dono, equipe, inicio, fim, lado_protegido, ticks_restantes }`
  em `linhas_defesa`/`proxima_linha_defesa_id` no `Mundo`; expiração e
  recarga em `avancar_linhas_defesa` (após `avancar_sabotagens`);
  `linha_defesa_recarga_ticks` no jogador; hash cobre a recarga ao fim do
  registro do jogador e as linhas ativas em ordem de id.
- `mover` recusa `CaminhoBloqueado` quando o segmento origem→destino
  cruza uma linha ativa (`segmentos_se_cruzam`, helper público com
  interseção própria por produto vetorial). `aplicar_dano_a_jogador`
  reduz 20% do dano de aliados no lado protegido (−1 = direita do vetor,
  convenção declarada) a ≤8 m do segmento, antes da absorção do escudo.
- Adaptações declaradas: lado protegido por convenção; raio de 8 m
  `[HIPÓTESE]` (GDD não fixa); bloqueio por interseção de segmento (sem
  colisão física); sem projéteis; instalação sobre Desafio de Ilha ativo
  não implementada (sem geometria no protótipo).
- Cliente: tecla `Digit2` (sem letras livres), sistema separado
  `solicitar_linha_defesa` reusando `destino_carga_piquete` com alcance
  8 m, 12º slot `2 Linha`, marcador 3D fino por id reconciliado
  (Cuboid unitário com escala/rotação pelo segmento; fora do alvo de UI
  das capturas), rótulo do feed. Servidor diff zero em produção
  (contagem 25 ações / 20 com destino).
- Prova: 4 testes novos no `sim` (criação/interdição/expiração/hash;
  resistência lado/equipe/raio; guardas+recarga+nível; interseção de
  segmentos com bordas) + suíte 204; lib 38; servidor 20; `./verify.sh`
  ALL STAGES OK (290 testes); 5 gates Python PASS; capturas headless
  11→12 slots medidas por pixel.
- R6 (`taskstoissues`) não executável neste alvo (BF-007): registrado no
  `analyze.md`, sem simulação de issue.
- Baseline append-only: entrada de `specs/090-linha-defesa/converge.md`
  adicionada ao `converge-append-only-baseline.json` (+1).

## 2026-12-16 — 2ª entrada (rodada ACR)

- ACR independente (contexto limpo, sem autoavaliação): sem bloqueadores;
  2 médios, 3 lows e 3 advisories tratados.
- [medium] `segmentos_se_cruzam` é interseção **própria**: manter a
  semântica (o conjurador parte sobre a linha; bloquear tocar o extremo
  congelaria o próprio dono) e corrigir spec, doc do helper, comentário
  e nome do teste; novos asserts cobrem "terminar/partir sobre a linha
  não cruza".
- [medium] canalização de 1 s do GDD não implementada: **adaptação
  declarada** na spec (execução instantânea, molde Escudo/Greve/Carga).
- [low] Teste de hash passou a isolar `linhas_defesa[i].ticks_restantes`
  e `linha_defesa_recarga_ticks` por mutação com restauração exata.
- [low] Contagens/comentários corrigidos: 20 ações com destino no doc de
  `acao_exige_destino`, 25 ações nas razões `#[expect]`, 1016px/12 slots,
  borda esquerda 132px; `analyze` corrigido (0 = sobre a linha, sem
  proteção; teste de tocar extremo não prometido).
- [advisory] Registrados: arredondamento inteiro da redução (<20% em
  dano baixo — fórmula da FR-090-4), `mover` com destino NaN aceito
  (pré-existente; serviços rejeitam), `proxima_linha_defesa_id` fora do
  hash (consistente com os demais contadores `proxima_*_id`).
