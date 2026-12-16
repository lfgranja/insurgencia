# Analyze — consistência spec→plan→tasks (087, read-only)

Verificação cruzada (nenhuma alteração de código nesta etapa):

- **FR-087-1 → plan §1/§3 → T002/T003**: token, constantes, nível 3,
  silêncio, cota 1/tick e `CargaEmRecarga` aparecem nas três camadas
  com os mesmos valores (25 / 6 m / 360 ticks).
- **FR-087-2 → plan §3 → T003**: segmento, largura 1,5 m (inclusiva),
  empurrão 2 m no vetor normalizado e exclusão do conjurador são
  decidíveis e testáveis; PNJs fora consta nos três.
- **FR-087-3 → plan §4 → T003**: lentidão reutiliza
  `MovimentoForaDoLimite` e o ramo existente do `mover`; decay em
  fase pré-`fase_skills` não colide com `fase_skills` (molde Greve).
- **FR-087-4 → plan §5 → T005**: tecla X livre no mapa atual
  (WASD/B/C/J/K/P/G/Q/H/R/F/T/E/L/Y/Z/U/V/N/I/M ocupadas); helper puro
  de destino antes do sistema Bevy.
- **FR-087-5 → plan §2/§6 → T002/T004**: campos novos ao fim do
  registro do jogador no hash; goldens do servidor atualizados por
  execução, não por edição manual de esperado.
- **R6**: não executável neste alvo (BF-007) — nenhuma issue simulada;
  rastreio por FR/T neste diretório.

**Veredito**: consistente; nenhum gap bloqueante. Lacunas assumidas e
registradas na spec (sem colisão, sem PNJs, instantânea) são
adaptações de protótipo com molde, não inconsistências.
