# Analyze — consistência spec→plan→tasks (093, read-only)

Verificação cruzada (nenhuma alteração de código nesta etapa):

- **FR-093-1 → plan §1/§3 → T002/T003**: token, 45 Fôlego, 20
  Suprimentos, 110 s, nível 6, dispensa de destino e `RevoltaEmRecarga`
  aparecem nas três camadas; silêncio bloqueia é declarado.
- **FR-093-2 → plan §2/§4 → T002/T003**: `Paramilitar` com id monotônico,
  offsets fixos, 200 PV, equipe do dono e 12 s de duração são testáveis;
  o hash cobre os campos.
- **FR-093-3 → plan §4 → T003**: cadência de PNJ reusada, alvo = jogador
  de equipe diferente mais próximo a ≤2 m (desempate distância→id), rota
  única de dano; aliados nunca alvo. Adaptações (estático, não alvo)
  constam na spec e no plan.
- **FR-093-4 → plan §5 → T005**: `Digit4` livre; arrays do HUD com 14
  entradas alinhadas; fileira 52/4/796 (620,9px ≤ 640) e 76/8/1184 com
  âncoras exatas; fonte 12px.
- **FR-093-5 → plan §2/§6 → T002/T004**: hash do jogador e dos
  paramilitares isolado por mutação; contagens 27/20 no servidor sem diff
  de produção.
- **R6**: não executável neste alvo (BF-007) — nenhuma issue simulada.

**Veredito**: consistente; nenhum gap bloqueante. Adaptações
registradas são derivações de protótipo com molde citado.
