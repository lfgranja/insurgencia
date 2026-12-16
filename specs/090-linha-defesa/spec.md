# Spec — Guerreiro R: Linha de Defesa (090)

- **Feature**: 090-linha-defesa
- **Tipo**: IMPLEMENTAÇÃO Fase 5 (GDD §10.6 Guerreiro R, `[HIPÓTESE]`)
- **Base**: `origin/dev` @ `19fe212` (089 mergeado)
- **Preservado**: nenhuma ação existente muda de custo/efeito; servidor
  valida o token pelas listas únicas do `sim`. `atacar_no`/`mover`
  mantêm seus fluxos fora das linhas ativas.

## Requisitos

- **FR-090-1 — Ação e contrato**: token `linha_defesa` em
  `ACOES_PERMITIDAS` (24→25), destino obrigatório a ≤8 m do conjurador
  (extremo da linha; a linha parte da posição do conjurador e não pode
  ter comprimento zero); custo 45 de Fôlego + 15 Materiais (débito
  imediato), recarga de 3150 ticks (105 s), nível mínimo 6, bloqueada
  por silêncio, 1 aplicação/conjurador/tick. Recusas tipadas:
  `LinhaDefesaEmRecarga` (nova), `DestinoInvalido`, `FolegoInsuficiente`,
  `SaldoInsuficiente`.
- **FR-090-2 — Estrutura**: cria
  `LinhaDefesa { id, dono, equipe, inicio, fim, lado_protegido, ticks_restantes }`
  em `linhas_defesa: BTreeMap<u64, LinhaDefesa>` (id monotônico).
  `lado_protegido` = −1, a direita do vetor origem→destino (**adaptação
  declarada**: o GDD não define o lado "atrás" e o conjurador está sobre
  a linha; a convenção é determinística e testável).
  `ticks_restantes = 240` (8 s), decrescido em `avancar_linhas_defesa`
  (fase pré-`fase_skills`); ao zerar, a linha é removida. Sinal
  `linha_defesa:<peer>:<id>`.
- **FR-090-3 — Bloqueio de passagem**: comando `mover` cujo segmento
  origem→destino **cruza** o segmento de uma linha ativa (interseção
  própria, incluindo tocar o destino sobre a linha) é recusado com
  `CaminhoBloqueado` (novo). Interseção em helper puro
  (`segmentos_se_cruzam`), orientação por produtos vetoriais, sem
  epsilon variável. Mover sem cruzar (mesmo do lado da linha) é aceito
  como hoje.
- **FR-090-4 — Resistência**: dano a jogador (`aplicar_dano_a_jogador`)
  cuja `equipe` é a do dono de alguma linha ativa, cuja posição está no
  `lado_protegido` (sinal do produto vetorial igual a −1) e a
  ≤8 m do segmento da linha é reduzido em 20% (inteiro:
  `dano - dano×20/100`), antes da absorção do escudo
  (`[HIPÓTESE]` no raio: o GDD não fixa distância; adaptação declarada).
  Fora do lado protegido, outra equipe, fora do raio ou linha expirada:
  dano integral.
- **FR-090-5 — Cliente**: tecla `Digit2` (sem letras livres) agenda com
  destino = posição + direção pressionada normalizada ×8 m (helper puro
  existente generalizado), após conferir nível ≥6, Fôlego ≥45,
  Materiais ≥15 e recarga zerada; 12º slot `2 Linha` com fração de
  recarga (fileira 1016px = 12×76 + 11×8 + 16, âncoras recalculadas);
  marcador fino da linha no mundo reconciliado por id (molde dos
  marcadores dinâmicos); rótulo do feed `linha_defesa` → "Linha de
  Defesa erguida".
- **FR-090-6 — Estado/hash/servidor**: linhas ativas entram no hash
  canônico (id, dono, equipe, inicio, fim, lado, ticks em ordem de id);
  `linha_defesa_recarga_ticks` no jogador também entra. Servidor
  headless sem diff em produção; contagem de contrato 24→25 nos testes
  do servidor (19 com destino permanece: o token novo exige destino).

## Fora do escopo

Instalação sobre Desafio de Ilha ativo (sem geometria de sobreposição no
protótipo — declarado), colisão física 3D, projéteis, empilhamento de
resistências de várias linhas (aplicada uma vez: maior redução única),
uso pelos bots locais, `Ouro`, demais habilidades da Fase 5.
