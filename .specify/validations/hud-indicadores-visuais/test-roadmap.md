# Roteiro de testes — 070-hud-indicadores-visuais

**ID:** `070-hud-indicadores-visuais` · **Origem:** assess Option A (`Verdict: go`)
**Escopo:** marcadores procedurais sincronizados do espelho, prompt por alcance, objetivo com direção/distância, painel em blocos com medidores — lógica de apresentação na lib pura.

## Pré-condições

- Branch `feature/070-hud-indicadores-visuais` em worktree própria, base `origin/dev` (`fa7d06b`).
- Superfícies: lib do cliente (testes unitários), binário Bevy (captura), suíte completa.
- **Venue de captura (instrução do operador, 2026-12-11):** nenhuma janela no display do operador (`:0`). Captura apenas via API de screenshot do próprio Bevy sob display virtual Xvfb próprio (`:99`), ou minimizada/virtualizada equivalente; foreground no `:0` está proibido neste ciclo.

## Passos

1. **Lib — objetivo:** mais próximo por distância, desempate pelo primeiro índice, lista vazia → `None`. Automatizável: sim (unitário).
2. **Lib — direção cardeal:** 8 setores + vetor zero ("local"). Automatizável: sim.
3. **Lib — prompt:** prioridade alavanca > ponto > nó nos limiares (2,0 / 1,0 / 2,0 m inclusivos). Automatizável: sim.
4. **Lib — barra textual:** clamp 0..=1, arredondamento, largura 0. Automatizável: sim.
5. **Cena:** marcadores de PNJs/súditos/nós/alavancas/ponto presentes e sincronizados (spawn pós-semeadura; cor de convertido; PNJ inativo oculta); dinâmicos reconciliados por id. Automatizável: parcial (código + captura; sem teste de cena automatizado).
6. **Painel:** blocos [Estado]/[Progresso]/[Debug] com barras vida/fôlego, medidores de canalização e sincronia, objetivo e prompt derivados do espelho. Automatizável: parcial (helpers testados; layout só por captura).
7. **Captura pareada:** antes (base) × depois (head) com mesmos parâmetros de venue/janela via screenshot API sob Xvfb. Automatizável: parcial — **bloqueado por instrução de venue do operador** para qualquer execução além da já obtida; registrar o obtido e o [NV] restante.
8. **Gate completo + gates Python:** `./verify.sh` e 5/5 PASS. Automatizável: sim.

**Rollback:** reverter os commits do ciclo (nenhum estado persistido; núcleo intacto).
