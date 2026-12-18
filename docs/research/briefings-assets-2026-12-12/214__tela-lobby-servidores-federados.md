# 214 — Tela de lobby de servidores federados (P2 — futuro) (tela completa)

> Briefing de asset — Insurgência, 2026-12-12. Verificação web ao vivo em fontes
> primárias; **[EV]** = visto na fonte (com URL) · **[NV]** = não verificado.
> Base: síntese `docs/research/2026-12-12-assets-insurgencia.md` (§7.3, §12.8) +
> GDD `docs/GDD - Insurgência.md` (§10 P1 soberania, §12, §14).

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 214__tela-lobby-servidores-federados |
| Asset (pt-BR) | Lobby federado (futuro): lista de servidores da comunidade, endereço direto, estado de conexão |
| Categoria | ui |
| Onda de criação | bloco 207–218 (telas completas) |
| Prioridade | **P2** |
| Depende de (IDs) | **pré-condição: rede real** (stack declarada no ADR-004 ausente do Cargo; spike de rede) · 211 (carg./conexão) · 210 (texto/endereço) |
| Bloqueia (IDs) | partida em rede (5v5 real não existe hoje) · 217 (chat/pings) |
| Impacto no jogador | identidade (soberania dos servidores) / legibilidade |
| Esforço estimado | XL — a tela é M; o XL é a rede que ela pressupõe e que não existe |
| Estado no repo hoje | ausente e **sem transporte**: servidor headless por stdin, sem sockets/async/Lightyear (AGENTS do repo) |

## 1. Objetivo e papel no jogo

Listar servidores federados da comunidade (P1 — Soberania do Jogador, GDD §10),
mostrar jogadores presentes na sala e conectar. **Pré-condições explícitas —
todas bloqueantes, nenhuma satisfeita hoje:**
1. Rede real (transporte, descoberta de servidores, handshake) — ADR-004
   declara Lightyear 0.31, **ausente do Cargo** hoje; servidor atual é CLI.
2. Protocolo de handshake versionado (módulo/hash — desenho no §11.1/§14.2 da
   síntese, **[NV]** enquanto não houver transporte).
3. Método de medição de **ping** definido — hoje ping é **[NV]**: sem transporte
   não há origem do número; exibir ping antes disso seria decorar com dado falso.
Até as três existirem, este briefing é desenho de tela: nada aqui entra em build
como funcionalidade anunciada.

**Wireframe textual (contêineres ancorados — nunca pixel absoluto):**

```text
Raiz = contêiner tela-inteira (safe-area manual)
└─ Painel centrado (coluna, largura máxima por token)
   ├─ Título "Servidores da comunidade"
   ├─ Linha de busca/filtro (TextInput) + botão Atualizar
   ├─ Lista de servidores (ListBox rolável): linha = nome · módulo/versão ·
   │     jogadores "n/10" · estado (forma+texto) · ping SOMENTE se medido [NV hoje]
   ├─ Painel da sala do servidor selecionado (jogadores por função ·
   │     sua função escolhida via 208 · botão Entrar)
   ├─ Endereço direto (TextInput) + Conectar
   └─ Aviso de estado quando vazio/erro (ver Estados)
Contêiner RODAPÉ (inferior): prompts do dispositivo ativo
```

**Foco inicial e vizinhos.** Foco inicial na **lista** (`ListBox`): ↑/↓ movem a
fileira ativa (`ActiveDescendant`, uma parada de Tab) **[EV]**
https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/struct.ListBox.html ;
→ entra no painel da sala (Entrar); ← volta à lista. Campo de endereço é a
última parada de Tab a partir de Entrar (↓). Esc = voltar ao Título (`pop`).

**Prompts do dispositivo ativo (rodapé).** Último dispositivo; em campo de
texto o rodapé troca para edição ("confirmar endereço · cancelar") — capturar
texto nunca sequestra Esc sem Cancelar nomeado.

**Pilha (push/pop).** `[Título] → push(Lobby) → push(Carregamento/Conexão-211) →
partida`. Desconectar voluntariamente volta ao Lobby (`pop` do 211), não ao
Título — retorno ao Título é ação explícita (Voltar).

**Estados.**
- *Vazio*: nenhum servidor respondeu → "Nenhum servidor encontrado" + Atualizar
  focado + endereço direto logo abaixo (o vazio nunca é beco).
- *Carregando*: buscando servidores (etapa nomeada "procurando servidores…",
  sem barra fingida — molde do 211) **[NV descoberta]**.
- *Erro*: servidor inalcançável/módulo incompatível → motivo em 1 linha na
  linha do servidor (forma+texto) e Entrar desabilitado; erro global usa o
  molde de erro do 211 com Tentar de novo/Voltar.
- *Ping*: coluna **ausente** até medição real existir (§9) — não mostrar "— ms"
  como se fosse medida.

## 2. Direção (visual/sonora/de conteúdo)

Quadro de avisos da Comuna: lista como pauta afixada, nomes de servidor como
faixas pintadas à mão (cada servidor é de uma comunidade — o nome é texto vivo,
nunca imagem). LOCK: moldura/tokens do 200–206; estado da sala por forma+texto.
EXCLUDES: ranking global, contador de "jogadores online" inventado, ping falso,
marca real de provedor. Tom: "Servidores da comunidade", "Entrar".

## 3. Entregáveis (lista fechada)

1. Linha de servidor (ListItem: nome, versão/módulo, lotação, estado) — montagem sobre tokens, 4 estados visuais.
2. Campo de endereço direto (TextInput + botão Conectar) — montagem.
3. Painel de sala (células jogador-função; função via 208) — montagem, texto vivo.
4. Ícones de estado de servidor (online/cheio/incompatível/inalcançável) ×4, forma+texto, 128 px.
5. Rodapé de prompts ×3 dispositivos + variante de edição de texto.

## 4. Especificações técnicas

- `ListBox`/`ListItem` + `ActiveDescendant` **[EV]**
  https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/struct.ListBox.html ;
  `TextInput`/`EditableText` do mesmo crate **[EV]**
  https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/
- Foco visível/não-obscurecido (2.4.7/2.4.11 AA) **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/focus-visible ·
  https://www.w3.org/WAI/WCAG22/Understanding/focus-not-obscured-minimum
- Linha da lista ≥44 px de alvo (2.5.8 mínimo 24 CSS px) **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum
- Handshake futuro: hash do módulo (§11.1 da síntese) **[NV]** sem transporte.
- Prompts Kenney CC0 **[EV]** https://kenney.nl/assets/input-prompts

## 5. Caminho de produção

1. **Gate zero:** spike de rede (transporte + descoberta + handshake) aprova o desenho de dados desta tela. Sem ele, só greybox textual local.
2. Lista alimentada por eventos de descoberta (nunca polling de frame).
3. Ícones de estado originais (§7.2) ou interinos CC BY creditados.
4. Greybox final-antes-da-rede: lista fixa de exemplos locais rotulados como exemplo — proibido parecer servidor real.

## 6. Licença e proveniência (ação obrigatória)

- Ícones de estado: originais ou interinos CC BY 3.0 por item (síntese §7.2), snapshot+hash no manifesto §11.
- Nomes de servidores de terceiros **exibidos em runtime** são dado vivo, não asset do pacote — nenhum nome real entra como arquivo sem cessão.
- Prompts Kenney CC0 **[EV]** (URL acima).

## 7. Acessibilidade e localização

- Estado e lotação por texto ("cheio", "3 de 10"), nunca só ponto colorido.
- Endereço direto é o caminho equivalente quando a descoberta falha (WCAG 2.5.8
  exceção "Equivalent" — mesmo espírito) **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum
- Escala 200%: lista rola verticalmente; painel da sala não cobre a fileira focada (2.4.11).

## 8. QA — critérios de aceitação (checáveis)

- [ ] **Pré-condição:** nenhum item desta tela marcado pronto antes do spike de rede aprovar dados reais.
- [ ] Lista vazia/inalcançável/incompatível com saída focável (Atualizar, endereço direto, Voltar).
- [ ] Ping ausente até haver medição real — testar ausência, não valor.
- [ ] Navegação completa por teclado/controle (lista → sala → endereço).
- [ ] Servidor com módulo incompatível não oferece Entrar.

## 9. Riscos, alternativas e pendências [NV]

- **Ping [NV]**: sem transporte não há RTT; método (eco de app vs transporte) é decisão do spike de rede.
- Descoberta de servidores federados (lista central? anúncio local? manual?) **[NV]** — decisão de arquitetura pendente no GDD §14/§15.
- Moderação/abuso de nomes de sala: fora do escopo desta tela; tratar com 217.
- Sem rede, este arquivo é especificação dormente: não implementar pela metade com dados simulados rotulados mal.
