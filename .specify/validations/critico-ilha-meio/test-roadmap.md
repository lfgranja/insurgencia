# Roteiro de testes — 067-critico-ilha-meio

**ID do feature:** `067-critico-ilha-meio` · **Backlog:** BF-009a
**Escopo de validação:** crítico da Ilha Meio como ação de rastreabilidade no `sim`, com hash divergence e ausência de efeito em winner/loot/pessoas.

## Pré-condições

- Branch base: head do PR #91 (`909116e`) em worktree própria `.specify/queue/worktrees/ciclo-067-heranca` (herança da sessão órfã de 2026-12-08; desenho reconciliado em `specs/067-critico-ilha-meio/analyze.md`).
- Código implementado: campo `critico_ilha_meio` em `Jogador`, inclusão em `serializar_jogadores`, token em `ACOES_PERMITIDAS`, `intentar_critico_ilha_meio`, `aplicar_critico_ilha_meio` com pré-condição de fase.
- Gates locais baratos executados antes do roteiro: `cargo check --locked --workspace --all-targets`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `cargo fmt --all -- --check`, `cargo test --locked --workspace`.
- Superfícies: CLI (`cargo run -p insurgencia-servidor -- --ticks N < comandos.txt`), lib do `sim` (testes de integração em `crates/sim/tests/simulacao.rs`), surjectivemente o cliente só reflete o hash (observável na HUD, não necessário para este roteiro).

## Passos

1. **Contagem de ações**: `ACOES_PERMITIDAS.len() == 18` e `intentar_critico_ilha_meio` está presente.
   - Ação: ler `crates/sim/src/lib.rs` e/ou executar o teste `coleta_eficiente_esta_na_whitelist_e_exige_destino`.
   - Resultado esperado: lista com 18 tokens, incluindo `intentar_critico_ilha_meio`.
   - Automatizável?: sim (já coberto por teste unitário de whitelist).
   - Rollback: remover o token e o campo do `Jogador`; reverter golden hashes dos testes que verificam `hash_estado`.

2. **Pré-condições observáveis (rejeição)**: crítico com partida encerrada, jogador morto ou já registrado é recusado com `CodigoRecusa::AcaoBloqueada` e não avança monotônicos. (O `sim` não tem enum `Fase`; ver `analyze.md` §1 — esta é a pré-condição equivalente adotada.)
   - Ação: construir `Mundo`, adicionar jogador, agendar comando com `acao = "intentar_critico_ilha_meio"` após aplicar o crítico uma vez (e, em mundo separado, com `resultado` preenchido), chamar `avancar_tick`, inspecionar recusa e `hash_estado`.
   - Resultado esperado: recusa `AcaoBloqueada` via validador; `critico_ilha_meio` inalterado (`None` no mundo encerrado, `Some(tick)` no repetido); `seq`/`request_id` do jogador inalterados.
   - Automatizável?: sim (teste de integração no `sim`).
   - Rollback: não aplicável (nenhuma mudança de estado).

3. **Crítico válido altera o hash**: jogador vivo, partida em curso, fôlego suficiente, executa o crítico; o hash muda e o campo `critico_ilha_meio` passa a `Some(tick)`.
   - Ação: construir `Mundo`, adicionar jogador, agendar `intentar_critico_ilha_meio` com monotônicos crescentes e sem destino, avançar um tick, comparar `hash_estado` antes/depois e inspecionar `critico_ilha_meio`.
   - Resultado esperado: `hash_estado` diverge do estado anterior sem crítico; `critico_ilha_meio == Some(tick_da_aplicação)`; `vida`, `suprimentos`, `materiais`, `suditos`, `pnjs`, `ilhas`, `resultado` inalterados; fôlego debitado em `CUSTO_CRITICO_FOLEGO`.
   - Automatizável?: sim (teste de integração no `sim`).
   - Rollback: revertar diff do `sim` e reverter golden hashes dos testes que verificam `hash_estado`.

4. **Fôlego insuficiente recusa sem débito**: jogador com `folego < CUSTO_CRITICO_FOLEGO` não aplica e o campo permanece inalterado.
   - Ação: construir mundo com jogador com fôlego baixo (campo público, ajustável no teste), validar/agendar o comando, avançar tick.
   - Resultado esperado: validador recusa com `FolegoInsuficiente`; `folego` não é debitado; `critico_ilha_meio` inalterado; monotônicos não avançam.
   - Automatizável?: sim (teste no `sim`).
   - Rollback: não aplicável.

5. **Ausência de efeito em winner/loot/pessoas**: execução do crítico em partida em curso não altera `resultado`, `suditos`, `pnjs`, `ilhas` (salvo marcação de rastreabilidade), `materiais`/`suprimentos`.
   - Ação: construir partida parcial (ex.: coleta + construção), aplicar crítico, comparar campos antes/depois.
   - Resultado esperado: `resultado`, `suditos`, `pnjs`, `ilhas` (controlada/reconquistada), `materiais`, `suprimentos` iguais; apenas `hash_estado` e `critico_ilha_meio` mudam.
   - Automatizável?: sim (teste no `sim`).
   - Rollback: não aplicável.

6. **Determinismo do hash com crítico**: duas execuções idênticas com o mesmo comando de crítico produzem o mesmo `hash_estado`.
   - Ação: executar o cenário de passo 3 em duas instâncias independentes com mesmo seed/entrada.
   - Resultado esperado: `hash_estado` idêntico nas duas execuções.
   - Automatizável?: sim (padrão `determinismo_*` já presente nos testes).
   - Rollback: revertar diff do `sim`.

7. **Golden hashes atualizados**: testes que afirmam `hash_estado` do estado inicial e de transições conhecidas continuam passando com os novos campos serializados.
   - Ação: executar `cargo test -p insurgencia-sim --test simulacao` e `cargo test -p insurgencia-servidor --test cli`.
   - Resultado esperado: 0 falhas; contagem de ações atualizada para 18 onde o golden depende da whitelist.
   - Automatizável?: sim (já executado).
   - Rollback: reverter os asserts atualizados e o diff do `sim`.

8. **Cliente reflete o hash (observável, complementar)**: mudança de `hash_estado` por crítico reflete no `DadosHud.hash` quando o cliente espelha o `Mundo`.
   - Ação: executar cliente com `--minimizado` e inspecionar `DadosHud.hash` via log/auditoria interna, se disponível; de outro modo marcar como `[NV]` de UI e depender do hash do `sim`.
   - Resultado esperado: hash curto mudou na HUD quando o crítico foi aplicado (observável se a superfície for instrumentada).
   - Automatizável?: parcial — cabe ao cliente exibir o hash; o comportamento relevante é no `sim`.
   - Rollback: não aplicável ao `sim`.

9. **Gates CI locais baratos (continuidade SDD)**: `check_sdd_completeness.py` (gap de `validate` e `release` fecha com os artefatos deste diretório), `check_work_order_dag.py`, `check_task_id_uniqueness.py`, `check_converge_append_only.py`, `hub_docs_gate.py`.
   - Ação: executar cada script.
   - Resultado esperado: `PASS` ou `FAIL` apenas onde gap de artefato for legítimo e comunicado.
   - Automatizável?: sim.
   - Rollback: não aplicável.

## Capturas

- Superfície CLI: captura de terminal do servidor com `intentar_critico_ilha_meio` em `Prepare` (recusado) e em `Skills` (aceito, hash divergente).
- Superfície lib: saída de `cargo test -p insurgencia-sim --test simulacao` filtrada para os testes de hash, whitelist e crítico (quando disponível).
- Superfície cliente: apenas se instrumentada; caso contrário, registrar "sem captura de UI — hash refletido no `sim`; cliente depende do `DadosHud.hash`".

## Flags

- `automatizável?`: sim para passos 1–7 e 9; parcial para 8 (depende de instrumentação de cliente).
- `rollback`: revertar diff do `sim` + golden hashes atualizados; reverter artefato de release.

## Evidência prevista

- Tabela `passo → comando/ação → saída observada → PASS/FAIL → referência de captura` em `evidence.md`.
- Gates executados com saída colada e data/hora.
