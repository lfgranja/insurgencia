# 212 — Tela pós-partida (resultado e resumo) (tela completa)

> Briefing de asset — Insurgência, 2026-12-12. Verificação web ao vivo em fontes
> primárias; **[EV]** = visto na fonte (com URL) · **[NV]** = não verificado.
> Base: síntese `docs/research/2026-12-12-assets-insurgencia.md` (§7.3) +
> GDD `docs/GDD - Insurgência.md` (§6, §12).

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 212__tela-pos-partida |
| Asset (pt-BR) | Tela pós-partida: desfecho (Autogestão na Ilha Central / derrota / abandono), resumo e próximos passos |
| Categoria | ui |
| Onda de criação | bloco 207–218 (telas completas) |
| Prioridade | P1 |
| Depende de (IDs) | bloco 010–024 (fontes/tokens) · bloco 200–206 · resultado do sim (`ResultadoPartida`) |
| Bloqueia (IDs) | retorno ao Título (207) · 215 (replay futuro a partir do resumo) |
| Impacto no jogador | identidade / legibilidade de gameplay |
| Esforço estimado | S — painel de leitura com uma ação primária; dados vêm por evento do espelho |
| Estado no repo hoje | parcial — o sim já produz desfecho e o cliente o descreve em texto na HUD (`crates/cliente/src/main.rs`), sem tela própria |

## 1. Objetivo e papel no jogo

Fechar o arco da partida (síntese §7.3: "Pós-partida") com o desfecho no centro:
vitória é **Autogestão na Ilha Central**, não destruição de base (GDD §6);
derrota e abandono pelo Pause (209) usam o mesmo molde com outro título. O
resumo mostra apenas fatos do espelho local por evento (tempo, ilhas
capturadas, função jogada) — nada de placar inventado. Este briefing não redefine
recompensa/XP: progressão é GDD §11 e só entra se o dado existir no sim.

**Wireframe textual (contêineres ancorados — nunca pixel absoluto):**

```text
Raiz = contêiner tela-inteira (safe-area manual); fundo = cena da partida atrás (instantâneo visível)
└─ Painel CENTRO (coluna; largura máxima por token)
   ├─ Título do desfecho (Oswald, grande): "Ilha Central em autogestão" | "A Comuna recuou" | "Partida abandonada"
   ├─ Linha de função+tempo (texto vivo tabular): função · duração · tick final/hash curto
   ├─ Grade de resumo (contêiner grade, células ícone+número+rótulo):
   │  ilhas capturadas · sincronias concluídas · canalizações interrompidas
   ├─ Linha de ações (Button ×2): Jogar de novo · Voltar ao título
   └─ (Replay — futuro, ver 215: botão ausente/desabilitado com rótulo honesto)
Contêiner RODAPÉ (inferior): prompts do dispositivo ativo
```

**Foco inicial e vizinhos.** Foco inicial em **Jogar de novo**. ←/→ entre as duas
ações; ↑/↓ não têm vizinho (grade é só leitura — células não são focáveis, para
não prender o foco em texto). Esc = Voltar ao título (mesma ação do botão, com
rodapé nomeando as duas).

**Prompts do dispositivo ativo (rodapé).** Último dispositivo, como nas demais
telas; nunca esconder que Esc/B volta ao título.

**Pilha (push/pop).** Substituição de fluxo: `[Partida] → pos-partida` (a
partida sai da pilha; não é modal sobre ela). Jogar de novo → `push(Embarque-208)`
com a mesma função pré-focada. Voltar → `pop` até a raiz `[Título]`, foco em Jogar.

**Estados.** *Carregando*: resumo montando por eventos — o painel aparece com o
título assim que o desfecho chega; células preenchem sem piscar (placeholder
"—", nunca 0 falso). *Vazio*: partida sem nenhum evento de resumo → grade com
"travessia registrada" + só título/hora (não inventar estatística).
*Erro*: resultado ilegível → título genérico "Partida encerrada" + ações (o
jogador nunca fica preso sem saída).

## 2. Direção (visual/sonora/de conteúdo)

Carimbo de ata: painel de ata de assembleia (papel/lona) com o título em Oswald
e um carimbo de forma+texto por desfecho (três carimbos distintos — forma nunca
é só cor). LOCK: tokens do 200–206; número tabular. EXCLUDES: troféu dourado de
"vitória arcade", confete, texto de IA como fundo, ranking entre jogadores
(a vitória é coletiva, GDD §12.1/P4). Tom: ata factual, uma frase no máximo sob
o título.

## 3. Entregáveis (lista fechada)

1. Três carimbos de desfecho (autogestão / recuo / abandono) PNG 256 px — forma+silhueta distintas, com texto dentro da forma legível a 128 px.
2. Ícones de célula do resumo ×3 (ilha capturada, sincronia, canalização interrompida) 128 px — reusam o conjunto §7.2 quando pronto.
3. Painel/montagem sobre tokens existentes (nenhum 9-slice novo).
4. Rodapé de prompts ×3 dispositivos.

## 4. Especificações técnicas

- Dados por evento do espelho local (HUD/pós-partida dirigidos por eventos —
  síntese §7); hash curto exibível já existe no cliente (`hash_curto`) **[EV local]**.
- Foco visível/não-obscurecido (WCAG 2.4.7/2.4.11 AA) **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/focus-visible ·
  https://www.w3.org/WAI/WCAG22/Understanding/focus-not-obscured-minimum
- Alvos ≥44 px (WCAG 2.5.8 mínimo 24 CSS px) **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum
- Desfecho distinguível por forma+texto+cor (GDD §12.4: nenhum estado só por cor;
  WCAG 1.4.1 "Use of Color" na Recomendação 2.2) **[EV]**
  https://www.w3.org/TR/WCAG22/ (Recommendation, 12 Dec 2024, conforme a casa
  do documento acessada na pesquisa).
- Prompts Kenney CC0 **[EV]** https://kenney.nl/assets/input-prompts

## 5. Caminho de produção

1. Sim/cliente expõem o desfecho como evento único (já descrito em texto na HUD atual).
2. Desenhar os 3 carimbos como família única (mesma moldura circular, silhueta interna distinta por desfecho).
3. Greybox: título de texto + ações; final adiciona carimbo/ícones.
4. Botão Replay só nasce com o 215 — até lá, ausente (não desabilitado mudo).

## 6. Licença e proveniência (ação obrigatória)

- Carimbos/ícones originais do projeto ou interinos CC BY 3.0 com crédito por ícone (síntese §7.2) — snapshot + hash no manifesto (§11).
- Prompts Kenney CC0 **[EV]** (URL acima). Vedado CC BY-SA/-NC/-ND no pacote.

## 7. Acessibilidade e localização

- Desfecho nunca só por cor: carimbo (forma) + título (texto) + frase.
- Resumo legível sem áudio; números tabulares alinhados sob escala 200%.
- Leitor de tela: título do desfecho é o nome da tela; células com rótulo texto, não só ícone.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Os três desfechos (autogestão/recuo/abandono) distinguíveis com filtro de daltonismo por forma+texto.
- [ ] Jogar de novo volta ao Embarque com a mesma função focada; Voltar/Esc vai ao título.
- [ ] Partida vazia de eventos não exibe zeros falsos.
- [ ] Hash/tick exibidos conferem com o do espelho local.
- [ ] Nenhum botão promete replay/ranking enquanto o dado não existir.

## 9. Riscos, alternativas e pendências [NV]

- Métricas finais do resumo (quais células) **[NV]** até o sim expor contadores estáveis — não fixar grade antes disso.
- XP/recompensa pós-partida pode não existir no MVP: se não existir no dado, não vira célula (GDD §11 decide, não este briefing).
- Replay depende do 215 (P2): manter a tela completa sem ele é o desenho correto.
