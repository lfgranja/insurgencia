# Research — Resiliência do Camponês

Fontes primárias locais (sem pesquisa externa):

- GDD §10.5 E: passiva, custo nenhum; 2%/s de vida máxima; 5%/s a até 4 m de recurso natural; gás lacrimogêneo suspende; continua durante a coleta. `[HIPÓTESE]` nos valores. §10.1: E desbloqueia no nível 3.
- Código (`origin/dev`): `vida` é `i64` sem constante de máxima (init literal 100); `regenerar_folego` (em `fase_finish`) já implementa o padrão “acumulador por período + suspensão por gás” para Fôlego — a Resiliência espelha esse padrão para vida, com acumulador próprio para as taxas fracionárias por tick (1 hp a cada 15 ticks base = 2/s; a cada 6 ticks junto a ponto = 5/s).
- Recurso natural disponível no núcleo: pontos de coleta (`pontos_coleta`, Ilha Inferior) — o proxy mensurável dos “recursos naturais” do GDD.
- Protótipo: habilidades anteriores ignoram `Funcao` no gate (só nível) porque o jogador do cliente nasce Artesão; a Resiliência segue o mesmo precedente (nível ≥ 3), desvio registrado.
- Risco empírico: regeneração base em nível ≥3 pode tocar asserts históricos de `vida`; o `analyze.md` pré-registra o fallback (só aura) se a suíte provar quebra em massa.
