# Decisão enxuta — discurso-inspirador (feature)

- **Slug**: discurso-inspirador
- **Decided**: 2026-12-17
- Veredito: go

**Roteamento (80/20 §4 + Anexo F)**: IMPLEMENTAÇÃO de regra canônica
(GDD §10.2, Intelectual Q) com consumidor nomeado (jogador no cliente
solo + CLI do servidor pelo novo token). Ciclo anterior foi CORREÇÃO
(091); este é IMPLEMENTAÇÃO. Placar impacto × confiança × fechamento ×
(6−esforço) × (6−risco), escala 1–5:

| Candidato | I×C×F×(6−E)×(6−R) | Nota |
|---|---|---|
| **Discurso Inspirador (Intelectual Q)** | 4×4×3×3×3 = **432** | buff de movimento reusa o fator de `mover` (088/091); Súditos e equipes já existem; só falta o campo moral |
| A Revolta (Camponês R) | 4×3×3×2×2 = 144 | ciclo de vida de PNJs seguidores com equipe novo |
| Plano Mestre (Intelectual R) | 4×3×3×2×3 = 216 | "revelar layout" sem névoa e debuff permanente por ilha sem associação PNJ↔ilha |

**Filtrados (eliminatório)**: Oficina de Campo, Aliança Mercantil (sem
Ouro), Propaganda do Intelectual W (sem visão), elites de fábrica (GDD
sem semântica de semeadura), rede real (assess `needs-clarification`).

**Escopo**: token `discurso_inspirador` (25→26), ação pessoal **sem
destino** (6ª exceção de `acao_exige_destino`), custo 25 de Fôlego,
recarga de 240 ticks (8 s), nível 1 (slot Q), bloqueada por silêncio,
1 aplicação/conjurador/tick. Ao conjurar: `moral_ticks=120` atribuído
ao conjurador e aos jogadores da mesma equipe a ≤`ALCANCE_DISCURSO_M`
(8 m), e `Sudito.moral_ticks=120` aos Súditos a ≤8 m. Moral de jogador:
limite de `mover` ×`FATOR_MORAL_MOVIMENTO` (1.2), multiplicado após a
lentidão. Moral de Súdito: avança +1 `propaganda_ticks` por tick além do
normal (conversão acelerada). Reaplicação atribui 120 (não acumula;
prevalece o maior). Recusa `DiscursoEmRecarga` (nova) + Fôlego.
Adaptações declaradas: sem velocidade de ataque (inexistente no
protótipo); panfletar = propaganda acelerada (o sim não tem ataque de
Súdito a estruturas); aura decidida no tick do cast (entrar depois não
ganha).
**Cliente**: tecla `Digit3`, 13º slot `3 Discurso`, fileira recalibrada
para 13 slots (compacto 56/4/792 → 617,8px físicos ≤ 640; normal
76/8/1100), fonte compacta 13px ("Rumores" ~55px em 56px), rótulo do
feed.
**Servidor**: diff zero em produção; contagens 26 ações / 20 com
destino (26 − 6 exceções).

**Sucesso**: testes no `sim` (buff atribuído só a aliados em alcance,
movimento ×1,2, expiração, propaganda de Súdito acelerada, recusas,
hash, determinismo) + lib do cliente (rótulo, fileira 13) + contagens do
servidor; captura headless antes/depois (12→13 slots); `./verify.sh` e
CI verdes; ACR ≤2 rodadas. R6 não executável (BF-007). Spec em
`specs/092-discurso-inspirador/spec.md` (FR-092-1..6).
