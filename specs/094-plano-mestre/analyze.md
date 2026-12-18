# Analyze — consistência spec→plan→tasks (094, read-only)

- **FR-094-1 → plan §1/§3 → T002/T003**: token, 40 de Fôlego em duas
  metades, 25 m, 2700 ticks, nível 6, silêncio e `PlanoEmRecarga` nas três
  camadas; morto recusado (`AcaoBloqueada`).
- **FR-094-2 → plan §4 → T003**: canalização de 90 ticks, cancelamentos
  (mover/dano/silêncio/morte/convertido/alcance/resultado) e "sem
  devolução" da metade já debitada são decidíveis e testados.
- **FR-094-3 → plan §4/§5 → T003**: completion debita a segunda metade,
  satura em `MAX_ENFRAQUECIMENTO_NO`, sinaliza e reduz o dano de PNJ
  efetivo. As duas adaptações (sem revelação; redução global) constam na
  spec, plan e release.
- **FR-094-4 → plan §6 → T005**: `TOTAL_SLOTS_HUD` elimina a deriva por
  ciclo (a ACR dos ciclos anteriores já apontou o teste que replicava a
  fórmula); âncoras exatas 48/4/792 e 76/8/1268.
- **FR-094-5 → plan §2/§7 → T002/T004**: hash cobre jogador e Nó,
  isolado por mutação; contagens 28/21 no servidor sem diff de produção.
- **R6**: não executável neste alvo (BF-007) — nenhuma issue simulada.

**Veredito**: consistente; nenhum gap bloqueante.
