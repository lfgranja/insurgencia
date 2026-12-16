# Analyze — consistência spec→plan→tasks (090, read-only)

Verificação cruzada (nenhuma alteração de código nesta etapa):

- **FR-090-1 → plan §1/§3 → T002/T003**: token, 45 Fôlego, 15
  Materiais, ≤8 m, 3150 ticks, nível 6, silêncio e
  `LinhaDefesaEmRecarga` aparecem nas três camadas; comprimento zero
  recusado (`DestinoInvalido`) é decidível.
- **FR-090-2 → plan §2/§4 → T002/T003**: `LinhaDefesa` com id
  monotônico, lado protegido por sinal de produto vetorial (0 = sobre a linha, sem
  proteção), duração de 240 ticks com expiração e hash em ordem de
  id são testáveis.
- **FR-090-3 → plan §3 → T003**: a interseção de segmentos é helper
  puro com testes de borda (cruzar, tocar extremo, paralelos); o
  encaixe no ramo `mover` da validação não altera o limite de
  movimento existente.
- **FR-090-4 → plan §5 → T003**: redução de 20% antes da absorção do
  escudo, condicionada a equipe+lado+raio; cada condição é um caso de
  teste isolável; empilhamento de linhas não acumula (maior redução
  única). O raio de 8 m é `[HIPÓTESE]` declarado (GDD não fixa).
- **FR-090-5 → plan §6 → T005**: `Digit2` livre; helper de direção do
  087 reutilizado; marcador por id no molde dos dinâmicos; fileira
  1016px com âncoras recalculadas por execução.
- **FR-090-6 → plan §2/§7 → T002/T004**: hash cobre linhas e recarga;
  contagem 25 no servidor sem diff de produção.
- **R6**: não executável neste alvo (BF-007) — nenhuma issue simulada.

**Veredito**: consistente; nenhum gap bloqueante. Adaptações
registradas (raio da resistência, bloqueio por interseção, sem
projéteis/colisão 3D) são derivações de protótipo com molde citado.
