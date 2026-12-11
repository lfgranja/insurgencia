# Decisão — Crítico da Ilha Meio

## Veredito: **hash no `Mundo::hash_estado`** (campo em `Jogador` + inclusão em `serializar_jogadores` + token em `ACOES_PERMITIDAS`).

Escopo: BF-009a — crítico da Ilha Industrial (Ilha 2 e Ilha 3, GDD §8.3) com efeito COLATERAL ZERO sobre `winner`/`loot`/`pessoas` (vitoria, loot, súditos, PNJs, fotos de vitória), mas rastreável no hash autoritativo do `sim` e na HUD do cliente.

## Porquê

### 1. Definição de "crítico" no GDD vs. no código

O GDD §8.3 define as duas ilhas da região como situações de mobilização coletiva (A Ocupação da Fábrica, Ilha 2; A Greve, Ilha 3), com pré-requisitos, tempo limite e simultaneidade — **não** define, contudo, uma primitiva `critico` nem formaliza o jogador crítico como entidade de jogo. No corte atual (`origin/dev = ca06cd5`), o `sim` **não tem** `IntentarCritico`, `CriticarIlhaIndustrial`, campo `critico_*` em `Jogador`, ou qualquer sistema de criticar. A observação de GDD e a realidade do código coincidem: o crítico é um **novo comportamento a entregar**, não uma primitiva existente que precise ser repaginada.

### 2. O que "só HUD/texto" resolveria e o que deixaria aberto

- **Só HUD/texto** (sem alterar `Mundo::hash_estado`): resolveria a exibição para o jogador, mas deixaria **sem rastreabilidade determinística** o fato de quem criticou a qual ilha e quando. Isso é insuficiente para um comportamento de jogo com duas features canônicas (Ilha 2 e Ilha 3), com pré-requisitos e tempo limite, que futuramente precisará de:
  - replay determinístico (o hash é a assinatura do estado);
  - validação de que o crítico não alterou winner/loot/pessoas (exigível pelo escopo BF-009a);
  - rastreabilidade de quem executou em audit/evidência;
  - compatibilidade com o protocolo `contratos` (17 ações existentes; um comando novo precisa de sua posição no contrato ou de justificativa explícita de que não é comando de protocolo).

### 3. O que "hash no `Mundo::hash_estado`" resolve

Inserir um campo em `Jogador` (ex: `critico_ilha_ticks: Option<(u64, i64)>` — id da ilha + ticks restantes de efeito, ou flag + metadados de rastreabilidade) e incluí-lo em `serializar_jogadores` faz com que:

- **o hash mude quando o crítico é aplicado** — o estado crítico torna-se parte da assinatura determinística, o que é o mínimo para um comportamento de jogo novo que toca jogador (e não winner/loot/pessoas);
- o efeito sobre winner/loot/pessoas seja **verificável por teste de hash divergence/convergence** dirigido ao comportamento e ao não-comportamento;
- a rastreabilidade (quem, qual ilha, quando) esteja disponível para evidência, replay e auditoria sem depender de UI;
- o token da ação (`intentar_critico_ilha_meio` ou similar) esteja posicionado explicitamente em `ACOES_PERMITIDAS` ou, se for registro puro não em ACOES, justificado e documentado.

### 4. Escolha operacional: hash com campo em Jogador, sem efeito sobre winner/loot/pessoas

Porque:
- O GDD não define uma primitiva de crítico existente — então a mudança é **nova funcionalidade**, e funcionalidade nova que toca jogador deve ser rastreável no hash (nem mais, nem menos);
- O escopo BF-009a é explícito: crítico que **não** altere winner/loot/pessoas — isso é exatamente o que um campo de rastreabilidade sem efeito direto em `resultado`, `suditos`, `pnjs`, `ilhas` (salvo marcação de ilha crítica para rastreabilidade) bobina;
- O cliente já exibe `hash_curto(&simulacao.0.hash_estado())` na HUD (`DadosHud.hash`), então a mudança do hash seria **observável na HUD sem trabalho extra do cliente** (o hash curto reflete qualquer mudança em `hash_estado`);
- Não incluir o crítico no hash seria-equivalent-to-declarar-o-comportamento-não-observável-pelo-sistema-autoritativo, o que é desqualificado para uma feature canônica de duas ilhas.

### 5. Fronteira explícita (o que NÃO entra)

Inclui:
- novo campo em `Jogador` de rastreabilidade do crítico (quem, qual ilha, efeito de tempo se houver);
- inclusão em `serializar_jogadores` e, consequentemente, no `hash_estado`;
- token correspondente posicionado explicitamente em `ACOES_PERMITIDAS` (ou justificativa documentada se não for ação de contrato);
- validação/agendamento no `sim` (pré-condição de fase, sem efeito sobre winner/loot/pessoas);
- sistema cliente de agendamento/validação antes de injetar o comando (se a feature exigir interação local);
- HUD de exibição do estado de crítico (complementar ao hash);

Não inclui:
- qualquer efeito sobre `resultado` (vitoria/derrota), loot (materiais/suprimentos/súditos/PNJ), estrutura de ilhas salvo marcação de rastreabilidade, ou anyone/anything que mude winner/loot/pessoas;
- alteração de proto/cânone do GDD — o GDD §8.3 continua descrevendo as duas ilhas como situações, não uma primitiva `critico` formal.

## Prova de conceito verificada (antes de codar)

- `Mundo::hash_estado` concatena `tick|epoch|match_id|jogadores|estruturas|nos|resistencia|resultado|ultima_recusa|sincronias_iniciadas|sincronia_ticks_restantes|sinalizadores|escalonada_ticks|escalonados` e hashsha2-hex — uma mudança em qualquer campo serializado dos jogadores reflete no hash (`serializar_jogadores` inclui `peer_id` + 35 campos do `Jogador`, `posicao` expandida em `x`/`y`).
- `struct Jogador` tem até `gas_lacrimogeneo_decimos` — sem campo de crítico; portanto a inclusão é nova e exige ajuste em `serializar_jogadores`.
- `ACOES_PERMITIDAS` tem 17 tokens fixos — sem crítico; um comando novo precisa de posição explícita ou justificativa documentada.
- Cliente: `DadosHud.hash` é populado por `hash_curto(&simulacao.0.hash_estado())` e exibido em `texto_hud` como `"Hash: {hash}\n"` — qualquer mudança em `hash_estado` é visível na HUD sem alterar o cliente além do necessário.

## Riscos e limitações

- A inserção de campo em `Jogador` muda os hashes de todos os testes que verificam hash canônico — os golden hashes existentes precisam ser atualizados junto (testes de simulacao, cli, qualquer um que use `hash_estado`). Isso é **parte da entrega**, não um risco demaları: o teste que afirma hash é a prova de que o estado novo é determinístico.
- Se a feature exigir interação do cliente para agendar o crítico, o cliente precisa validar antes de injetar (como `mover`, `vandalismo`, `coleta_eficiente`, `sinalizar_sincronia` já fazem).
- Decisão reversível apenas por PR novo que remonte o campo — mas remontar é aceitável; o hash é a garantia de que o estado é o que o sistema diz que é.

## Veredito (adendo de herança, 2026-12-11)

**go** — herdar o ciclo 067 da sessão órfã `20261208T120000Z-ciclo-067-critico-ilha-meio` (heartbeat 2026-12-08T12:48Z, sem worktree/stash) e drenar o PR #91 (VERMELHO: `gates` fail, diff só de spec, sem implementação) em branch própria a partir do head `909116e`, com o desenho do `analyze.md` (pré-condição observável equivalente, campo `Option<i64>`, sem sistema de fases novo). R6 não executável neste ALVO (sem adaptador; BF-007). Sessão herdante: `20261211T121658Z-ciclo-067-heranca`.

## Referência

- GDD §8.3 (Ilha Industrial — A Ocupação da Fábrica (Ilha 2), Ilha Industrial — A Greve (Ilha 3));
- `crates/sim/src/lib.rs`: `Mundo`, `hash_estado`, `serializar_jogadores`, `struct Jogador`, `ACOES_PERMITIDAS`, `ValidacaoComandos`;
- `crates/cliente/src/main.rs`: `DadosHud`, `coletar_dados_hud`, `texto_hud`, `hash_curto`.
