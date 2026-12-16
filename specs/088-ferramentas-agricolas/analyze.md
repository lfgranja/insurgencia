# Analyze — consistência spec→plan→tasks (088, read-only)

Verificação cruzada (nenhuma alteração de código nesta etapa):

- **FR-088-1 → plan §1/§3 → T002/T003**: token, custo 10, recarga 90,
  nível 2, dispensa de destino e `FerramentasEmRecarga` aparecem nas
  três camadas com os mesmos valores; a não-bloqueio por silêncio é
  adaptação declarada nas três (spec FR-088-1, plan §1).
- **FR-088-2 → plan §2/§3 → T002/T003**: alternância
  None→Enxada→Familiaridade e sinal com sufixo de postura são
  decidíveis e testáveis; hash ao fim do registro (plan §2) casa com
  FR-088-6.
- **FR-088-3 → plan §4 → T003**: os dois ganchos (`aplicar_ataque`,
  `aplicar_ataque_pnj`) e o padrão de cadência 4/5 estão nomeados;
  a adaptação "velocidade de PNJ = cadência" consta na spec e no
  plan — sem contradição com FR-088-4 (Familiaridade não inflige).
- **FR-088-4 → plan §5 → T003**: Delta por proximidade a Ponto de
  Coleta (adaptação declarada, molde Resiliência 069) e fatores
  1,25/0,865 consistentes; a camada de validação é a mesma da
  lentidão do 087 (FR-088-6/plan §5).
- **FR-088-5 → plan §6 → T005**: tecla O é a única letra livre no
  mapa atual (todas as demais têm sistema associado; `C` é a coleta);
  helper puro de rótulo antes do sistema Bevy; largura da fileira
  recalculada com âncoras de teste revisadas por execução (molde 087).
- **FR-088-6 → plan §2/§7 → T002/T007**: goldens atualizados por
  execução (não por edição manual de esperado); contagem 23 ações
  (18 com destino) no servidor sem diff de produção.
- **R6**: não executável neste alvo (BF-007) — nenhuma issue simulada;
  rastreio por FR/T neste diretório.

**Veredito**: consistente; nenhum gap bloqueante. Adaptações
registradas (sem silêncio, cadência 4/5, Delta por coleta,
multiplicadores na validação) são derivações de protótipo com molde
citado, não inconsistências.
