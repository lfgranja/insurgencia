# Analyze — consistência spec→plan→tasks (097, read-only)

- **FR-097-1 → plan (registro/nível/silêncio) → T001**: token único no `ACOES_PERMITIDAS`, nível 3 (slot E) e bloqueio por silêncio, como as demais habilidades.
- **FR-097-2 → plan (validação) → T004**: cinco recusas nomeadas (`DestinoInvalido`, `FolegoInsuficiente`, `SaldoInsuficiente`, `MonopolioEmRecarga`, `MonopolioAtivo`), com ordem determinística e testes de igualdade exata.
- **FR-097-3 → plan (lógica/efeito) → T003**: débito atômico de Ouro e Fôlego, recarga, 240 ticks com +5 Ouro a cada 30 e liberação; borda coberta.
- **FR-097-4 → plan (coleta) → T003/T006**: dois jogadores no teste de restrição; dono mantém o ciclo, o outro não inicia.
- **FR-097-5 → plan (hash) → T005**: dois campos no ponto e um no jogador; teste de sensibilidade.
- **FR-097-6 → plan (dispatch) → T003**: conjunto `BTreeSet` por tick, padrão das ações existentes.
- **Gaps**: nenhum FR sem task; nenhuma task sem FR (T007–T009 são processo). R6 N/A (BF-007); cliente declarado fora.
