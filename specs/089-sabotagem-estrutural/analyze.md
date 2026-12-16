# Analyze — consistência spec→plan→tasks (089, read-only)

Verificação cruzada (nenhuma alteração de código nesta etapa):

- **FR-089-1 → plan §1/§3 → T002/T003**: token, 45 Fôlego, 30
  Materiais, 5 m, 3000 ticks, nível 6, silêncio e
  `SabotagemEmRecarga` aparecem nas três camadas com os mesmos valores;
  o débito de Materiais só no completion é declarado nas três.
- **FR-089-2 → plan §2/§4 → T002/T003**: campos próprios (não reusa
  `no_alvo`/`no_acao_no` da Propaganda); os seis gatilhos de
  cancelamento são enumeráveis e testáveis; a ordem (`avancar_sabotagens`
  antes de `fase_skills`) preserva a sequência de fases.
- **FR-089-3 → plan §4 → T003**: o dano reusa o cálculo do §6.2 de
  `atacar_no` (extraído para helper) e `inativo_ticks=241` segue o molde
  de consumo no próprio tick; a adaptação dos 600 nominais consta na
  spec e no plan; o +25% fora de escopo é explícito nas duas.
- **FR-089-4 → plan §5 → T005**: `Digit1` não conflita (R = Propaganda
  no Nó; nenhuma tecla `Digit*` em uso); helper puro antes do sistema
  Bevy; largura 924px com âncoras revisadas por execução.
- **FR-089-5 → plan §2/§6 → T002/T004**: hash ao fim do registro;
  contagem 24 no servidor sem diff de produção.
- **R6**: não executável neste alvo (BF-007) — nenhuma issue simulada.

**Veredito**: consistente; nenhum gap bloqueante. Adaptações
registradas (contato a 5 m, dano capado, sem marca, Materiais no
completion) são derivações de protótipo com molde citado.
