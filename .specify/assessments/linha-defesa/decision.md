# Decisão enxuta — linha-defesa (feature)

- **Slug**: linha-defesa
- **Decided**: 2026-12-16
- Veredito: go

**Roteamento (80/20 §4 + Anexo F)**: IMPLEMENTAÇÃO de regra canônica
(GDD §10.6, Guerreiro R) com consumidor nomeado (jogador nível ≥6 no
cliente solo + CLI do servidor pelo novo token). Ciclo anterior foi
IMPLEMENTAÇÃO (089). Placar impacto × confiança × fechamento ×
(6−esforço) × (6−risco), escala 1–5:

| Candidato | I×C×F×(6−E)×(6−R) | Nota |
|---|---|---|
| **Linha de Defesa (Guerreiro R)** | 3×4×3×3×3 = **324** | molde `Barreira` + rota única de dano + geometria de segmento (087) já existentes |
| Plano Mestre (Intelectual R) | 4×3×3×2×3 = 216 | "revelar layout" sem névoa de guerra e debuff permanente por ilha sem associação PNJ↔ilha |
| A Revolta (Camponês R) | 4×3×3×2×2 = 144 | ciclo de vida de PNJs seguidores novo |
| Discurso Inspirador (Intelectual Q) | 4×3×2×2×3 = 144 | velocidade de ataque inexistente no `sim` |

**Filtrados (eliminatório)**: Oficina de Campo, Aliança Mercantil
(sem Ouro), Propaganda do Intelectual (sem visão), elites de fábrica
(GDD sem semântica de semeadura), rede real (assess
`needs-clarification`).

**Escopo**: token `linha_defesa` (24→25), destino obrigatório a ≤8 m do
conjurador (fim da linha; a linha parte da posição do conjurador), custo
45 de Fôlego + 15 Materiais, recarga de 3150 ticks (105 s), nível
mínimo 6, bloqueada por silêncio, 1 aplicação/conjurador/tick.
`LinhaDefesa { id, dono, equipe, inicio, fim, lado_protegido, ticks_restantes: 240 }`
em `linhas_defesa: BTreeMap`; duração expira em `avancar_linhas_defesa`.
Movimento: `mover` cujo segmento origem→destino **cruza** uma linha ativa
recusa com `CaminhoBloqueado` (novo; interseção de segmentos como helper
puro). Resistência: dano a jogador da mesma equipe do dono, do lado
protegido (semiplano pelo sinal do produto vetorial, molde de criação) e
a ≤8 m da linha é reduzido em 20% (`[HIPÓTESE]` no raio; o GDD não fixa
distância). Instalar sobre Desafio de Ilha ativo: **não implementado** —
o protótipo não tem geometria de sobreposição do desafio (declarado).
Hash cobre as linhas ativas.
**Cliente**: tecla `Digit2` (sem letras livres), 12º slot `2 Linha`
com fração de recarga (fileira 1016px), marcador fino da linha no mundo
(molde dos marcadores dinâmicos), rótulo do feed.
**Adaptações declaradas**: raio de 8 m para a resistência; bloqueio por
interseção de segmento (sem colisão física); sem projéteis.

**Sucesso**: testes no `sim` (criação/duração/expiração, bloqueio de
cruzamento sem bloquear aliados do lado livre, resistência só do lado
protegido/equipe/raio, recusas, hash, determinismo) + helper puro na
lib (interseção) + lib do cliente (rótulo, fileira 1016px); servidor com
contagem 25; captura headless antes/depois (11→12 slots, linha no
mundo); `./verify.sh` e CI verdes; ACR ≤2 rodadas. R6 não executável
(BF-007). Spec em `specs/090-linha-defesa/spec.md` (FR-090-1..6).
