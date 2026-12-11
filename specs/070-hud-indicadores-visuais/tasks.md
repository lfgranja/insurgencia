# Tasks 070 — HUD base e indicadores visuais

- [ ] T001 Lib pura: helpers de apresentação (`objetivo_mais_proximo`, `direcao_caridal`, `prompt_interacao`, `barra_texto`) com testes unitários (desempates, setores cardeais, limiares, clamps).
- [ ] T002 Cena: marcadores procedurais sincronizados do espelho (PNJs, súditos, nós com estado, alavancas, ponto de coleta) + dinâmicos reconciliados por id (barreiras, pontes, armadilhas).
- [ ] T003 Painel: blocos legíveis (estado com barras vida/fôlego, progresso/canalização e sincronia como medidores, debug separado), prompt contextual e objetivo (direção+distância) em `DadosHud`/`texto_hud`.
- [ ] T004 Verificação visual: captura antes/depois pareada + `./verify.sh` + 5 gates Python; evidência, `converge.md`, R4 antes de R7.
