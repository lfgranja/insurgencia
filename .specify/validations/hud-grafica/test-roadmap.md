# Roteiro de testes — 071-hud-grafica

**ID:** `071-hud-grafica` · **Origem:** Option A widgets do assess enxuto (feedback "zero HUD" do 070).
**Escopo:** painel de recursos com barras gráficas, medidor central de sincronia, barra de canalização sobre o avatar, contador de presença, mapa de rotas (M), debug recolhível (F1).

## Pré-condições

- Branch `feature/071-hud-grafica` em worktree própria, base `origin/dev` (`29b5b6b`).
- **Venue (instrução vigente do operador):** nenhuma janela no display dele — capturas apenas via screenshot API sob Xvfb próprio (display dedicado) ou headless readback; foreground proibido.

## Passos

1. **Lib — fração:** clamp 0..=1 (0, metade, cheio, acima, total ≤0). Automatizável: sim.
2. **Lib — presença:** contagem por ilha greybox (dentro/fora/vazia). Automatizável: sim.
3. **Painel de recursos:** barras Vida/Fôlego proporcionais + rótulos numéricos, Materiais/Suprimentos com flash ao gastar, presença na ilha. Automatizável: parcial (valores via espelho; layout por captura).
4. **Medidor de sincronia:** visível só com janela/falha aberta; pips por sinalizador, barra decrescente, contador. Automatizável: parcial (lógica por código; visual só com janela aberta — idle não exibe, por desenho).
5. **Barra de canalização:** sobre o avatar durante construção/coleta/ponto/propaganda_no; vermelha ~0,8 s ao interromper. Automatizável: parcial (código; captura em idle mostra oculta).
6. **Mapa M:** overlay alterna sem pausar; ilhas preenchidas por controle, Central com borda dupla. Automatizável: parcial (captura idle mostra fechado, por desenho).
7. **Capturas antes/depois:** antes = base `29b5b6b` headless readback (câmera 3D, sem UI — assimetria declarada); depois = head do ciclo via screenshot API sob Xvfb. Automatizável: sim (ferramenta), com a assimetria registrada.
8. **Gate completo + Python:** `./verify.sh` e 5/5 PASS. Automatizável: sim.

**Rollback:** reverter os commits do ciclo (nenhum estado no núcleo; sementes já em metros desde o ciclo 070).
