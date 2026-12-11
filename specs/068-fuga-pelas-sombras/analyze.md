# Análise 068 — Fuga pelas Sombras (pré-implementação, read-only)

**Modo:** análise read-only (11). Nenhum artefato anterior é alterado por esta análise.

## Matriz fase → presente/ausente → desbloqueante

| Fase | Artefato | Estado |
|---|---|---|
| 00 constituição | v1.2.2 | presente |
| 01–05 assess (intake/research/define/shape/decide) | `.specify/assessments/fuga-pelas-sombras/` (5 arquivos) | presente; R1 `Veredito: go` (324/3125) |
| 06 specify | `spec.md` (FR-068-1..4) | presente |
| 07 clarify (R3) | defaults na spec (mover não quebra; bônus = barricada ≤3 m) | R3 = 0 |
| 08 plan / 09 checklist | `plan.md`, `checklists/quality.md` | presente |
| 10 tasks | `tasks.md` T001–T004 (abertas) | presente |
| 11 analyze | este arquivo | presente |
| 11b R6 | — | **não executável** neste ALVO (sem adaptador; BF-007) — nunca simulado |
| 12 implement | — | próxima fase |
| 13 converge / 27 validate / 26 release | `converge.md`; `.specify/validations/fuga-pelas-sombras/`; `.specify/releases/…` | ausentes até a evidência (R4 antes de R7) |

## Consistência spec × código (verificado por leitura)

- **Não há** `invisivel`/`fuga` no núcleo nem no cliente (grep = 0): campo novo, sem colisão.
- **Nível:** `nivel_minimo_para_acao` mapeia W=2 para escudo/construções — adicionar `"fuga_pelas_sombras" => 2` mantém o gate único em `validar` e `fase_skills`.
- **Silêncio:** incluir o token em `acao_bloqueada_por_silencio` (como o crítico no ciclo 067, ACR) + guarda no próprio `validar_fuga_pelas_sombras` para valer também no tick.
- **Decaimento:** novo `avancar_fuga_sombras` entre os subsistemas cronometrados **antes** de `fase_skills` (ordem de `avancar_escudos`): aplicação no tick T grava 90/150; o decremento só começa em T+1 — testes devem contar ticks a partir da aplicação.
- **Quebra (ponto delicado):** os ramos de `fase_skills` são de dois tipos — os que atribuem `atualizar_monotonicos = aplicar_…(bool)` (coleta_eficiente, atacar_pnj, analise, escudo, armadilha, vandalismo, critico, sinalizar_alavanca) e os `void` (`atacar_forte` via `aplicar_ataque`, `atacar_no` via `aplicar_atacar_no`). Desenho: gancho central no bloco `if atualizar_monotonicos` (exclui `mover` e a própria fuga) **mais** chamada interna nos dois ramos void de ataque, no ponto de sucesso já consumado (em `aplicar_ataque`: após `ataques.insert` e débito, junto do `get_mut` do atacante; em `aplicar_atacar_no`: após `avancada.insert(id)` e seus guardas, antes do dano). Canalizações/mover/coletas não quebram.
- **Bônus de estrutura:** `Barreira` tem `posicao` pública e há helper de teste que a constrói (`simulacao.rs:722`) — o teste insere barricada a ≤3 m sem jogar a canalização de 45 ticks.
- **Hash:** dois campos novos ao fim de `serializar_jogadores` mudam hashes absolutos; precedente 067 indica que só asserts de contagem (18→19) devem falhar — confirmar por execução, nunca ajustar às cegas.
- **Cliente:** tecla `I` livre; padrão `solicitar_critico` (validar → só então monotônicos) reutilizável; `DadosHud`/`texto_hud`/`DICA_TECLAS` recebem campo/linha/dica como no ciclo 067.

## Desenho final

Constantes `CUSTO_FUGA_FOLEGO=25`, `TICKS_FUGA_BASE=90`, `TICKS_FUGA_ESTRUTURA=150`, `RECARGA_FUGA_TICKS=360`, `ALCANCE_ESTRUTURA_FUGA_M=3.0` (todos `[HIPÓTESE]`); campos `invisivel_ticks`/`fuga_recarga_ticks`; token sem destino; `validar_fuga_pelas_sombras` (resultado/vida/silêncio → `AcaoBloqueada`, recarga → variante própria `FugaEmRecarga` seguindo o padrão `EscudoEmRecarga`/`ArmadilhaEmRecarga`, fôlego → `FolegoInsuficiente`); `aplicar_fuga_pelas_sombras` no padrão escudo/crítico; `avancar_fuga_sombras`; quebra central + 2 ganchos void.

## Riscos

- Quebra central pode zerar invisibilidade em ramo bool cujo sucesso é parcial — mitigado listando os ramos no teste (ataque quebra, mover não).
- Recarga de 360 ticks com dois jogadores no espelho do cliente (peer alvo treino) — decremento é por jogador, sem interação.
- R6 bloqueada (BF-007) não bloqueia a implementação pela constituição vigente.
