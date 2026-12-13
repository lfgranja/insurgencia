# Spec — Agitador R: Greve Geral (086)

- **Feature**: 086-greve-geral
- **Tipo**: IMPLEMENTAÇÃO Fase 5 (GDD §10.4 Agitador R, ultimate)
- **Base**: `origin/dev` @ `4478bf7` (076–085 mergeados)
- **Preservado**: nenhuma ação existente muda; servidor valida o token pela lista única.

## Requisitos

- **FR-086-1 — Ação e contrato**: token `greve_geral` em
  `ACOES_PERMITIDAS` (20→21), destino obrigatório a ≤25m do conjurador;
  custo 45 de Fôlego, recarga de 3600 ticks, nível mínimo 6, bloqueada
  por silêncio (molde do vandalismo), 1 aplicação por conjurador/tick.
  Recusas tipadas: destino ausente/longe (`DestinoInvalido`), Fôlego
  insuficiente e recarga (`GreveEmRecarga` novo). **Adaptação declarada**:
  execução instantânea (sem os 0,5s do GDD, molde das demais instantâneas).
- **FR-086-2 — Defesas inoperantes por 6s**: todo PNJ ativo e toda
  armadilha recebem `inoperante_ticks=180` atribuído. PNJ inoperante não
  incrementa a cadência de ataque (congela inclusive contador parcial);
  armadilha inoperante decrementa só o próprio timer — arme, duração e
  gatilho congelam. Decay de 1/tick nas fases pré-`fase_skills`
  existentes. Torres não existem no protótipo: defesas = PNJs + armadilhas.
  O congelamento é um instantâneo do cast: armadilhas criadas depois
  operam normalmente; no tick do cast, PNJs já nascem congelados
  (`fase_ataque_pnjs` roda após `fase_skills`), mas uma armadilha ainda
  pode armar/disparar nesse tick (`avancar_armadilhas` roda antes) —
  assimetria de ordem de fases declarada.
- **FR-086-3 — Sem ilha no protótipo (adaptação)**: PNJs/armadilhas não
  têm `ilha_id`; o efeito é **global** sobre as defesas do mundo, não
  "ilha alvo". Sobre a restrição do GDD (nunca a Ilha Central): nós,
  desafios de ilha, sincronia e alavancas nunca são tocados, mas um PNJ
  ou armadilha posicionado nas coordenadas da Central **é** congelado
  pelo efeito global, e conjurar "na Central" não é recusado (não há
  geografia de ilha) — conformidade parcial declarada; o núcleo do
  objetivo final (captura dos Nós) permanece fora do alcance da ação.
  Sem exigência de defesa em alcance.
- **FR-086-4 — Revelado por 8s**: conjurador recebe
  `revelado_ticks=240` (atribuído) e o mundo emite o sinal
  `greve_geral:<peer_id>` ao feed; no cliente, o rótulo do sinal é
  próprio e o minimapa esconde jogador remoto invisível **não** revelado
  (helper puro: visível sse `revelado>0 || invisivel==0`). O próprio
  jogador local continua sempre visível.
- **FR-086-5 — Contrato e superfície**: `greve_recarga_ticks` +
  `revelado_ticks` (Jogador), `inoperante_ticks` (Pnj/Armadilha) no hash
  ao fim de cada registro; cliente: tecla `U` no PNJ ativo mais próximo
  ≤25m (sem PNJ em alcance, nada é agendado — a ação do `sim` não exige
  defesa no destino, mas o cliente mira num guarda como nos moldes);
  8º slot `U Greve` com fileira de 680px de layout na geometria vertical.

## Fora de escopo

Torres/máquinas de desafio (inexistentes), ilha/geografia de defesas,
marcador 3D do revelado, mapa de rotas, elites semeadas, rede, dependências.

## Aceite

1. Testes no `sim`: guardas (alcance/Fôlego/recarga/nível/silêncio)
   recusam sem consumir monotônicos; cast atribui 180/240; PNJ congela
   cadência parcial e não fere ninguém, retomando após expirar;
   armadilha congela arme/duração/gatilho e volta a disparar; hash cobre
   os três campos; forjado sem validação não aplica.
2. Regressões (rumores 084, penalidade 081, bots 077/080, geometria 079)
   verdes; servidor aceita o token via linha stdin.
3. Captura headless sem janela com o 8º slot e o evento no feed (ou o
   estado do slot na recarga), conforme o venue.
4. `./verify.sh` verde local e CI verde no head exato; ACR ≤2 rodadas.
