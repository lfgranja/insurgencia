# Especificação 067 — Crítico da Ilha Meio

**ID do feature:** `067-critico-ilha-meio`
**Backlog:** BF-009a — criticar ilhas e sutil a qualquer jogador (Ilha Industrial / Rota Central, GDD §8.3).
**Âncora SDD:** marcar `067-critico-ilha-meio` em `.specify/feature.json`.
**Estado initial:** não implementado; o artefato atual define o escopo e o comportamento esperado para entrada, validação e entrega.

## 1. Intentos (FR/T, rastreáveis em `tasks.md`)

- **FR-067-1 (T001):** o sistema oferece ao jogador um modo de criticar a Ilha Industrial como resposta ao Desafio da Ilha, visível na HUD como registro (`Some(tick)`), com codificação para futuro consumo remoto (materialização de responsabilidade; não console livre nem texto livre do jogador). Emenda do ciclo (ver `analyze.md` §1): o corte entregue não carrega texto do crítico — só o registro tick/jogador no hash.
- **FR-067-2 (T002):** o crítico **altera o hash `Mundo::hash_estado`** quando aplicado (campo em `Jogador` + inclusão em `serializar_jogadores` + token em `ACOES_PERMITIDAS` ou justificativa documentada), sem alterar winner/loot/pessoas. Registra quem criticou e quando (tick, jogador) para rastreabilidade futura.
- **FR-067-3 (T003):** o crítico respeita pré-condições observáveis do estado autoritativo (partida em curso, jogador vivo, ainda não criticou, Fôlego suficiente), com rejeição tipada (`CodigoRecusa::AcaoBloqueada`/`FolegoInsuficiente`). Emenda do ciclo (ver `analyze.md` §1): o núcleo não modela as fases Deadline/Mark/Assertion como enum; a pré-condição equivalente é o estado observável, não uma fase sintética criada só para esta ação.
- **FR-067-4 (T004):** o cliente tem chave(s) documentada(s) e linha(s) na HUD que refletem o estado do crítico do espelho local; o servidor valida o comando como qualquer outro (monotônicos, destino, nível, fôlego/semaforos se aplicável).

## 2. Regras de negócio (Estado → Estado)

- A crítica é uma ação de jogador, não de PNJ; só quem está na partida pode emitir.
- A crítica registra **quem**, **o que**, **onde** (ilha/contexto) e **quando** (tick); sem interação seletiva de mecanismo de jogo alheio (se houver, é `INTEIRANHACAO`).
- A crítica não vira sistema de taxa, karma, ranking nem bloqueio de jogador; qualquer efeito além de registro/HUD é `DESENHADURA`.
- O formato do registro pode pré-ordenar o joelho Futuro (RDE), mas não conjura funcionalidade não existente; se o "crítico remoto" não existe, isso fica como `PENDENTE_DE_REALIZACAO`.

## 3. Critérios de aceitação

- O jogador consegue emitir o crítico na Ilha Industrial quando a pré-condição da fase é satisfeita; o comando é rejeitado quando não satisfeita, com código de recusa específico, sem avançar monotônicos.
- O estado do jogo depois da crítica é idêntico em vitória/loot/pessoas ao antes; a mudança observável é a marcação/HUD **e a alteração do hash_estado** quando aplicado.
- O cliente exibe o estado do crítico de forma legível; o servidor rejeita comandos fora de forma/monotônicos/nível/fase com os mesmos códigos do restante do jogo.

## 4. Fronteiras (o que não entra)

- Não implementar sistema de penalidade, reputação ou efeito sobre outros jogadores.
- Não estender a regra de vitória nem o loop de coleta.
- Se houver discrepância entre "crítico como texto/HUD" × "crítico como sistema de moderação", definir no `tasks.md` qual é o escopo desta entrega; em dúvida, escolher o menor.

## 5. Riscos e observações

- Diferença com PR #63 do executor (BF-015a): este ciclo não repete "três alavancas"; ele reabre o item como crítico da Ilha Industrial com escopo definido em FR-067-*.
- O "público" que consome o crítico (moderação remota, RDE, etc.) é um arco futuro; aqui só entrar o registro/HUD **com hash** (decisão de escopo) se for o menor corte que cumpre FR-067-*.

## 6. Verificação esperada

- `cargo test` com casos para a ação crítica (válido, rejeitado por fase, monotônico, destino, nível) e para **hash divergence quando aplicado** + ausência de mudança em winner/loot/pessoas.
- `cargo clippy` e `cargo fmt` limpos.
- 5 gates Python PASS.
