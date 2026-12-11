# Especificação 068 — Fuga pelas Sombras (Agitador W)

**ID do feature:** `068-fuga-pelas-sombras`
**Backlog:** BF-002 (habilidades do elenco GDD §10) — Agitador W, GDD §10.4.
**Âncora SDD:** `068-fuga-pelas-sombras` em `.specify/feature.json`; decisão R1 `go` em `.specify/assessments/fuga-pelas-sombras/decision.md`.
**Clarify (R3):** 0 esclarecimentos; defaults registrados abaixo.

## 1. Intentos (FR/T, rastreáveis em `tasks.md`)

- **FR-068-1 (T001):** `fuga_pelas_sombras` válida torna o jogador invisível por 90 ticks (3 s) ou 150 ticks (5 s) havendo barricada a até 3 m, custando 25 de Fôlego, com recarga de 360 ticks (12 s); duração/recarga restantes serializados no `hash_estado` (determinismo).
- **FR-068-2 (T002):** recusas tipadas sem débito nem avanço de monotônicos: partida encerrada, jogador morto, silenciado, em recarga ou com Fôlego insuficiente; nível < 2 bloqueado pelo gate comum de nível (W).
- **FR-068-3 (T003):** atacar (`atacar_forte`/`atacar_pnj`/`atacar_no` aplicados com sucesso) ou aplicar outra habilidade encerra a invisibilidade no mesmo tick; `mover` **não** quebra. A invisibilidade decai 1/tick até zerar.
- **FR-068-4 (T004):** cliente agenda por tecla documentada (`I`) validando no espelho local, e a HUD exibe `Invisível:` com os ticks restantes; o servidor headless aceita o token (sem destino) e deriva as mesmas recusas do validador do núcleo.

## 2. Regras de negócio (Estado → Estado)

- Estrutura/muro do bônus de duração = barricada ativa (`Barreira`) cuja posição dista ≤ 3 m da posição do jogador no tick da aplicação; sem barricada, 90 ticks.
- Valores são `[HIPÓTESE]`/protótipo (GDD §10.4), registrados como constantes `CUSTO_FUGA_FOLEGO`, `TICKS_FUGA_BASE`, `TICKS_FUGA_ESTRUTURA`, `RECARGA_FUGA_TICKS`, `ALCANCE_ESTRUTURA_FUGA_M`.
- Revelação por torre/Análise Materialista (critério GDD) fica **fora do corte**: não há torres nem sistema de visão no núcleo (registrado no `analyze.md`); a invisibilidade é estado autoritativo observável na HUD/hash, sem efeito de combate além da quebra/revelação por ação do próprio jogador.
- Sem efeito sobre resultado, loot, visão de terceiros (inexistente), dano ou movimento (o tick de movimento não muda).

## 3. Critérios de aceitação

- Válida simples: 90 ticks, débito 25, recarga 360, hash muda; decaimento de 1/tick visível em ticks seguintes.
- Válida junto a barricada (≤3 m): 150 ticks.
- Recusas (silenciado/recarga/Fôlego/nível/partida encerrada/morto): `CodigoRecusa` tipada, sem débito, sem `seq`/`request_id` novos, campo inalterado.
- Quebra: após fuga válida, aplicar `atacar_forte` com sucesso zera a invisibilidade no mesmo tick; `mover` aplicado a mantém.
- CLI: token sem destino aceito; com coordenadas recusado; silenciado recusado com o mesmo código do restante.

## 4. Fronteiras (o que não entra)

- Sistema de visão, torres de defesa, marcadores inimigos na HUD.
- Ocultação do avatar 3D no cliente (só estado na HUD).
- Qualquer mudança em dano, velocidade (`mover` inalterado) ou regra de vitória.

## 5. Verificação esperada

- `cargo test` com casos para os critérios acima + determinismo em duas instâncias.
- `cargo clippy`/`cargo fmt` limpos; `./verify.sh` verde; 5 gates Python PASS.
