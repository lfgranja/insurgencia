# Analyze — consistência spec→plan→tasks (092, read-only)

Verificação cruzada (nenhuma alteração de código nesta etapa):

- **FR-092-1 → plan §1/§3 → T002/T003**: token, 25 Fôlego, 240 ticks,
  nível 1, dispensa de destino (6ª exceção) e `DiscursoEmRecarga`
  aparecem nas três camadas; silêncio bloqueia é declarado.
- **FR-092-2 → plan §2/§3 → T002/T003**: atribuição (nunca soma) a
  aliados em 8 m, decay próprio e hash são decidíveis e testáveis;
  a aura decidida no tick do cast é adaptação declarada (entrar depois
  não ganha).
- **FR-092-3 → plan §4 → T003**: o multiplicador entra **após** os
  fatores existentes do ramo `mover`; composição com lentidão
  (0,85 × 1,2) e Familiaridade (1,25 × 1,2) é testável por borda.
- **FR-092-4 → plan §5 → T003**: propaganda extra de Súdito é adaptação
  declarada (sem ataque de Súdito a estruturas no protótipo); não
  converte sozinho (limiar existente preservado).
- **FR-092-5 → plan §6 → T005**: `Digit3` livre (Digit1/2 ocupados);
  fileira de 13 recalibrada com âncoras exatas (56/4/792 e 76/8/1100) e
  fonte compacta 13px ("Rumores" ~55px em 56px), ambas testáveis.
- **FR-092-6 → plan §2/§7 → T002/T004**: hash cobre os três campos;
  contagens 26/20 no servidor sem diff de produção.
- **R6**: não executável neste alvo (BF-007) — nenhuma issue simulada.

**Veredito**: consistente; nenhum gap bloqueante. Adaptações
registradas (sem velocidade de ataque, panfletar = propaganda
acelerada, aura no cast) são derivações de protótipo com molde citado.
