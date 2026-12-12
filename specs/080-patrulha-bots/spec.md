# Spec — Patrulha dos bots locais (080)

- **Feature**: 080-patrulha-bots
- **Tipo**: IMPLEMENTAÇÃO (assess `patrulha-bots` com `Verdict: go`)
- **Base**: `origin/dev` @ `9038dc0` (076–079 mergeados)
- **Preservado**: sem `--bots`, cliente/sim idênticos ao 079; líderes 4–6 e a vitória do harness de 077 intactos; `sim` intocado.

## Requisitos

- **FR-080-1 — Patrulha stateless na policy**: em `comandos_bots`, peers
  `>= 7` (somente) emitem no máximo um `mover` por chamada: passo clampado
  de 0,9m rumo ao canto corrente de `(±120,±90)m` (ciclo por
  `(tick/300 + peer) mod 4` — longe o bastante para aparecer deslocado no
  minimapa), derivado da posição atual e do tick do `Mundo`.
  Guardas: peer presente
  com idle definido, `imobilizado_ticks == 0`, nenhum `mover` do peer já
  enfileirado e destino ≠ posição (já sobre o canto corrente) ⇒ não emite. Cada comando
  é pré-validado (`seq`/`request_id` do `Jogador` + 1) antes de retornar.
- **FR-080-2 — Marcadores 7–10 no minimapa**: o spawn do minimapa ganha
  `PontoMinimap(7..=10)` (cores próprias, mesmo tamanho dos peers 1/2) e a
  sincronização resolve `7..=10 → jogadores.get(peer)`; peer ausente ⇒
  marcador oculto (sem `--bots`, os quatro somem sozinhos).
- **FR-080-3 — Harness íntegro**: com os 10 peers semeados como na flag, a
  patrulha mantém cada bot 7–10 dentro dos limites dos cantos
  (`|x|≤120, |y|≤90`) ao longo de 20 ticks com posição mudando, e a partida
  completa do 077 continua
  vencendo com hash reproduzível entre duas execuções (o hash muda —
  são comandos novos — mas segue determinístico).
- **FR-080-4 — Zero toque no núcleo**: nenhuma mudança em `crates/sim`,
  `crates/servidor` ou `crates/contratos`; sem `--bots` nenhuma patrulha
  roda e nenhum marcador aparece.

## Fora de escopo

Patrulha de líderes 4–6; avatares 3D para bots; molduras 4–10; waypoints
além dos cantos de patrulha; velocidade/distância parametrizáveis; rede.

## Aceite

1. Testes da policy verdes: passo ≤1,0m válido a partir de cada idle,
   guardas (imobilizado/enfileirado) silenciosas, lote
   misto sem `mover` de líder nem `propaganda_no` de patrulha, harness
   de vitória do 077 intacto.
2. Captura headless sem janela com `--bots` (1280×720, frame avançado):
   marcadores 7–10 visíveis no minimapa e deslocados dos idles; sem a
   flag, minimapa idêntico ao 079.
3. `./verify.sh` verde local e CI verde no head exato; ACR ≤2 rodadas.
