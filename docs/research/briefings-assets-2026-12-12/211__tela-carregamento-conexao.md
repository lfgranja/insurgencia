# 211 — Tela de carregamento / conexão (tela completa)

> Briefing de asset — Insurgência, 2026-12-12. Verificação web ao vivo em fontes
> primárias; **[EV]** = visto na fonte (com URL) · **[NV]** = não verificado.
> Base: síntese `docs/research/2026-12-12-assets-insurgencia.md` (§7.3) +
> GDD `docs/GDD - Insurgência.md` (§12.5, §14).

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 211__tela-carregamento-conexao |
| Asset (pt-BR) | Tela de carregamento: etapas nomeadas, progresso honesto, cancelamento e erro recuperável |
| Categoria | ui |
| Onda de criação | bloco 207–218 (telas completas) |
| Prioridade | P1 |
| Depende de (IDs) | bloco 010–024 (fontes/tokens) · bloco 003–007 (spike de carregamento de assets/glTF) · 208 (função escolhida) |
| Bloqueia (IDs) | partida (só entra após concluir) · 214 (lobby futuro reusará os estados de conexão) |
| Impacto no jogador | legibilidade de gameplay / acessibilidade |
| Esforço estimado | S — uma tela passiva com progresso por etapa e dois destinos (partida/voltar) |
| Estado no repo hoje | ausente — cliente sobe direto; servidor é CLI `--ticks` sem conexão |

## 1. Objetivo e papel no jogo

Cobrir o intervalo entre confirmar o embarque (208) e a partida, e — no futuro —
a tentativa de conexão (214). Hoje **não há rede real**: o servidor é um CLI
headless que lê comandos de stdin e imprime hash por tick; não há sockets,
matchmaking ou lobby. Portanto este briefing especifica o carregamento **local**
de assets/mundo agora, e os estados de conexão como pré-condição explícita para
quando a rede existir — nenhum rótulo promete servidor/ping antes disso.

**Wireframe textual (contêineres ancorados — nunca pixel absoluto):**

```text
Raiz = contêiner tela-inteira (safe-area manual), fundo = key-art escurecida do 207
└─ Coluna CENTRO (âncora: centro; largura máxima por token, nunca fixa em px)
   ├─ Título da etapa atual (texto vivo): "Montando o arquipélago…" (1 linha)
   ├─ Barra de progresso determinada (trilho + preenchimento por %) ou,
   │  quando indeterminada, a etapa nomeada sem % fingida
   ├─ Contador "etapa k de n" (texto tabular vivo)
   └─ Linha de ação (Button): Cancelar — volta à tela anterior
Contêiner RODAPÉ (inferior): prompts do dispositivo ativo (só Cancelar/voltar)
```

Etapas nomeadas mínimas (locais, hoje): carregar fontes → carregar módulos/
pacote (`modulo.yaml`) → montar mundo → posicionar função escolhida. Conexão
(futura): resolver servidor → handshake de protocolo/hash do módulo → ingressar
— **[NV]** é desenho, não fato: depende da rede real (ADR-004 declara
Lightyear 0.31 **ausente do Cargo** no estado atual — síntese §0/AGENTS).

**Foco inicial e vizinhos.** Foco inicial em **Cancelar** (única ação; durante
o carregamento saudável ela é a única saída). Sem vizinhos — ←/→/↑/↓ não fazem
nada e o foco não sai da tela. Ao concluir, a tela faz `pop`/transição para a
partida sem exigir confirmação.

**Prompts do dispositivo ativo (rodapé).** Uma ação só: cancelar/voltar no
dispositivo ativo (tecla, B/○). O mapa de console do GDD §12.2 é **[SUPOSIÇÃO]**
— o rodapé o reflete, não o valida.

**Pilha (push/pop).** `[Título] → [Embarque] → push(Carregamento) → partida`.
Cancelar = `pop` para Embarque (foco devolvido à carta escolhida). Erro =
permanece nesta tela no estado de erro com botões Tentar de novo / Voltar
(abaixo) — nunca beco sem saída focável.

**Estados.**
- *Carregando* (saudável): etapa nomeada + "k de n"; % só quando a etapa é
  mensurável — spinner infinito sem nome de etapa é proibido por este briefing.
- *Vazio*: não se aplica.
- *Erro recuperável* (asset/módulo faltante, hash divergente): título troca para
  o motivo em 1 linha + botões **Tentar de novo** (foco inicial) e **Voltar**.
- *Conexão* **[NV/futuro]**: "sem servidor alcançável" usa o mesmo molde
  (motivo + Tentar de novo/Voltar); nenhum ping é exibido enquanto medição de
  ping não existir — ping aqui é **[NV]**, não número decorativo.

Onboarding: esta tela **não** é lugar de tutorial (GDD §12.5: nada >3 linhas,
primeiro Desafio de Ilha é a aula). Dica rotativa de gameplay foi cogitada e
rejeitada neste escopo: texto de ensino em tela de loading viola o espírito do
§12.5 e envelhece rápido.

## 2. Direção (visual/sonora/de conteúdo)

Mesmo fundo do 207 com véu mais forte; barra como trilha de corda/palma com
preenchimento de tinta de carimbo. LOCK: tokens do 200–206; uma linha por etapa,
sem frase de efeito. EXCLUDES: barra decorativa que mente %, texto de dica de
tutorial, "conectando ao servidor…" enquanto não houver servidor.

## 3. Entregáveis (lista fechada)

1. Barra de progresso determinada (trilho/preenchimento 9-slice por token) + variante indeterminada (etapa nomeada sem %).
2. Molde de erro (ícone forma+texto, botões Tentar de novo/Voltar) — PNG de ícone 128 px + montagem.
3. Textos vivos: etapa atual, "k de n", motivo de erro (nenhum arquivo).
4. Rodapé de prompts ×3 dispositivos (só ação cancelar/voltar).

## 4. Especificações técnicas

- Progresso dirigido por **eventos** das etapas (não polling por frame — skill
  `game-ui-ux` e síntese §7); o app atualiza o widget (estado externo MVC do
  crate) **[EV]** https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/
- Foco visível e não-obscurecido também no estado de erro (WCAG 2.4.7/2.4.11
  AA) **[EV]** https://www.w3.org/WAI/WCAG22/Understanding/focus-visible ·
  https://www.w3.org/WAI/WCAG22/Understanding/focus-not-obscured-minimum
- Cancelar é alvo ≥44 px (WCAG 2.5.8 mínimo 24 CSS px) **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum
- Limite de pacote/cliente do GDD §14.1 (cliente ≤100 MB; módulo ≤25 MB) via
  síntese §0.3/§11.3 — carregamento local não pode virar desculpa p/ estourar.
- Handshake futuro por hash de módulo (§11.1 da síntese) **[NV]** até a rede existir.

## 5. Caminho de produção

1. Spike do bloco 003–007 define quais cargas são mensuráveis hoje (fontes, glTF, mundo procedural).
2. Montar barra+etapas sobre tokens; ligar a eventos reais de conclusão de etapa.
3. Greybox: etapa textual pura sem barra; final troca tema.
4. Estados de conexão ficam prontos no molde, **desligados**, até o ID de rede existir — tela não promete conexão que não há.

## 6. Licença e proveniência (ação obrigatória)

- Nenhum asset raster novo além de tokens/prompts dos blocos de origem (Kenney CC0 **[EV]** https://kenney.nl/assets/input-prompts, snapshot+hash §11).
- Ícone de erro: original ou Lucide ISC (chrome de UI, síntese §7.2) com crédito registrado.

## 7. Acessibilidade e localização

- Etapa anunciada por texto (não só barra): quem não vê a barra ouve/lê "etapa k de n".
- Erro identificável em texto (WCAG 3.3.1 espírito via GDD §12.4); foco sempre visível.
- Escala 200% sem cortar "Tentar de novo/Voltar"; pt-BR.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Toda etapa exibida corresponde a evento real (log de etapas = texto na tela).
- [ ] Cancelar no meio volta ao Embarque com foco restaurado, sem deixar carga zumbi.
- [ ] Remover um asset propositalmente → estado de erro com Tentar de novo/Voltar focáveis.
- [ ] % nunca exibido quando a etapa é indeterminada.
- [ ] Nenhum texto promete servidor/ping enquanto a rede não existir.

## 9. Riscos, alternativas e pendências [NV]

- **Rede real não existe [NV]** — ping, handshake e timeout de conexão são desenho futuro (depende de 214 e do spike de rede/Lightyear).
- Cargas mensuráveis na pinada 0.20.1 (glTF) **[NV]** até o spike do bloco 003–007.
- Timeout numérico de etapa/conexão: decisão pendente — não fixar número neste briefing.
