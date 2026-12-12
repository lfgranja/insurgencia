# Problem Definition: testar sem depender de debug

- **Slug**: hud-base-sem-debug
- **Created**: 2026-12-11
- **Inputs used**: intake.md | research.md | input do usuário (relato do operador)

## Problem Statement

Quem roda e testa o Insurgência hoje precisa ler mensagens de debug e uma
parede de texto para saber o estado do jogo — quanto tem de vida/fôlego/
materiais, quanto resta para a sincronia e para a canalização, o que já foi
convertido e onde está o próximo objetivo — porque a superfície primária da
tela é texto sem fundo/largura e o debug nasce ligado, enquanto os widgets
e marcadores existentes ocupam papel secundário, redundante ou oculto.

## Affected Users & Stakeholders

- **Users**: operador/testador em sessão local (único jogador real hoje, no
  espelho local) — paga o custo de leitura por sessão; gasta atenção
  conferindo duas superfícies duplicadas (texto × gráfico) para o mesmo
  recurso `[EV, high]`.
- **Stakeholders**: operador (decide aceite por captura e relato) — exigência
  de prova sem janela no seu display; projeto (GDD §12 como contrato de
  interface, constituição SDD/gates) — qualquer mudança de UI exige
  screenshots before/after versionados e gate verde.

## Goals

- O testador responde, só olhando a tela primária e sem abrir o debug, às
  três perguntas do GDD §12.1: aliados presentes na ilha, tempo restante da
  sincronia, falta para a canalização terminar.
- Uma única fonte visível por estado: nada de canais contraditórios
  (texto × medidor) nem de recursos duplicados em duas superfícies.
- O estado de conversão de súditos/Nós e a interrupção de canalização são
  identificáveis sem depender só da cor.
- A tela primária permanece legível nos tamanhos de janela de teste
  (incl. minimizada/headless de captura) sem transbordar nem sobrepor.

## Non-Goals

- Networking real, matchmaking, lobby ou 5v5 (Lightyear é ADR-004 declarado
  e ausente do Cargo; fora deste assess por constituição/AGENTS).
- Frames de aliados remotos, feed de alertas de rede e prontidão de ult por
  telemetria de rede (inexiste fonte de dados real hoje).
- Reescrever a HUD do zero ou trocar stack de UI/assets (widgets 070/071
  já existem em código; o problema é promoção/correção, não ausência total).
- Customização plena (posições livres, presets, temas) e acessibilidade
  completa (narração completa, remapeamento total, alto-contraste
  configurável) — além do piso mínimo de legibilidade.
- Regras canônicas novas de jogo (valores `[HIPÓTESE]` seguem protótipo).

## Success Metrics

- 0 dependência primária do debug: com o debug recolhido, as três perguntas
  do GDD §12.1 são respondíveis pela tela primária (baseline hoje:
  auditoria completa só no debug `[EV]`; presença da sincronia só parcial).
- 0 contradições texto × medidor nos estados de sincronia (idle, janela
  aberta, escalonada/falha, sucesso) — baseline hoje: ≥2 estados
  contraditórios e medidor ausente no gatilho da falha `[EV, high]`.
- 0 duplicação de recursos entre texto principal e painel gráfico
  (baseline hoje: Vida/Fôlego/Materiais/Suprimentos nas duas superfícies `[EV]`).
- 0 estados primários cor-só: convertido e interrupção legíveis por
  forma/rótulo além da cor (baseline hoje: 2+2 estados cor-só `[EV]`).
- 0 rótulos primários abaixo de 18px e 0 texto primário sem fundo sobre a
  cena (baseline hoje: 14/16px e `TextoEstado` sem backing `[EV]`).
- Evidência: capturas before/after versionadas dos estados interativos
  (sincronia aberta/escalonada, canalização ativa/interrompida, mapa aberto)
  em venue virtual — baseline hoje: estados interativos `[NV]` nas capturas.

## Cost of Inaction

Cada sessão de teste continua pagando leitura de debug/parede de texto como
interface primária, com atenção dividida entre superfícies duplicadas e
risco de decidir com base em canal contraditório na sincronia — exatamente
o momento em que a informação mais importa. O custo é recorrente por sessão
e cresce com o estado (mais contadores só existem no debug), sem nenhum
custo de construção para evitá-lo além do escopo mínimo.

## Open Questions

- Herdadas do intake/research (destino único já dado no `research.md`):
  NC-1/OQ-proveniência — build exata do relato segue `[NV]` (não bloqueante;
  problema redefinido por código atual).
- `[NEEDS CLARIFICATION: NC-2-resíduo — legibilidade e escala em janela real/minimizada e custo ms/frame: validar no specify/implantar via capturas pareadas e medição, não neste assess.]`
- `[NEEDS CLARIFICATION: NC-3-resíduo — prontidão de aliados só é representável no espelho local; frames/feed remotos aguardam networking existir.]`

## Restrições nomeadas

Constituição do subrepo (SDD ordenado, determinismo, verificação honesta);
`AGENTS.md` (pt-BR, zero `unwrap/expect` em produção, gate `./verify.sh`
`--locked` com fmt por último, venue sem janela, screenshots obrigatórios
em UI); GDD §12 (três perguntas, contraste ≥4,5:1, cor+número+forma);
plataforma pinada Bevy 0.20.1; sem rede no Cargo.
