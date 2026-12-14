# Spec — Guerreiro E: Carga de Piquete (087)

- **Feature**: 087-carga-piquete
- **Tipo**: IMPLEMENTAÇÃO Fase 5 (GDD §10.6 Guerreiro E, `[HIPÓTESE]`)
- **Base**: `origin/dev` @ `d96d17d` (086 mergeado)
- **Preservado**: nenhuma ação existente muda de custo/efeito; servidor
  valida o token pela lista única. Lentidão altera só a validação de
  `mover` enquanto ativa (×0,85 do limite).

## Requisitos

- **FR-087-1 — Ação e contrato**: token `carga_piquete` em
  `ACOES_PERMITIDAS` (21→22), destino obrigatório a ≤6 m do conjurador
  e distinto da posição atual; custo 25 de Fôlego, recarga de 360
  ticks, nível mínimo 3 (slot E), bloqueada por silêncio (molde
  Greve/vandalismo), 1 aplicação por conjurador/tick. Recusas tipadas:
  destino ausente/longe/zero (`DestinoInvalido`), Fôlego insuficiente
  e `CargaEmRecarga` (novo). **Adaptação declarada**: execução
  instantânea no tick do comando (sem os 0,5 s de preparação do GDD,
  molde Escudo/Greve).
- **FR-087-2 — Deslocamento e corredor**: o conjurador move-se para o
  destino. Cada outro jogador a ≤1,5 m do segmento origem→destino
  (distância ponto-segmento, fronteira inclusiva) é empurrado 2 m na
  direção do vetor origem→destino e recebe `lentidao_ticks=60`
  atribuído. O conjurador não se atinge. PNJs não são empurrados
  (limitação declarada: protótipo sem equipes; "inimigos" do GDD =
  demais jogadores). Sem colisão com terreno/barreiras/pessoas — mesma
  semântica de teleporte validado do `mover` atual.
- **FR-087-3 — Lentidão**: vítima com `lentidao_ticks>0` tem o limite
  por comando de `mover` multiplicado por 0,85 na validação; destino
  acima do limite reduzido recusa `MovimentoForaDoLimite` (código
  existente). Reaplicação atribui 60 (não acumula). Decay de 1/tick na
  fase pré-`fase_skills` das cargas (mesma posição relativa dos demais
  `avancar_*`). Imobilizado não bloqueia a carga do conjurador (molde
  Greve: só silêncio) nem o empurrão da vítima.
- **FR-087-4 — Cliente**: tecla `X` agenda `carga_piquete` com destino
  = posição do jogador local + direção de movimento pressionada
  (WASD/setas, normalizada no helper puro da lib) ×6 m; espelho local
  confere nível ≥3, Fôlego ≥25 e recarga zerada antes de agendar. Slot
  próprio na fileira de ações com fração de recarga; rótulo do feed
  `carga_piquete:<peer>` → "Carga de Piquete: empurrão em linha".
- **FR-087-5 — Estado/hash/servidor**: `carga_recarga_ticks` e
  `lentidao_ticks` entram no hash ao fim do registro do jogador;
  servidorheadless sem diff em produção (token e destino vêm da lista
  única do `sim`); contagens de contrato 21→22 nos testes do servidor.

## Fora do escopo

Dano de impacto, empurrão de PNJs/Súditos, colisão física, botas de
velocidade contínua, uso pelos bots locais, barra 3D do trajeto,
`Ouro` e demais habilidades da Fase 5.
