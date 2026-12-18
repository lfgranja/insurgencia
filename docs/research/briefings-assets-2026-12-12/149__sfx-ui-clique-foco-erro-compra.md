# 149 — SFX de UI: clique, foco (teclado/gamepad), volta, erro surdo e compra

| Campo | Valor |
|---|---|
| ID / arquivo | 149__sfx-ui-clique-foco-erro-compra |
| Asset (pt-BR) | Efeitos sonoros de interface (clique, foco, retorno, erro, compra) |
| Categoria | áudio |
| Onda de criação | bloco 140 |
| Prioridade | P0 |
| Depende de (IDs) | 140, 142 (moedas da compra) |
| Bloqueia (IDs) | — |
| Impacto no jogador | legibilidade de navegação (foco ouvido sem depender de cor) / acessibilidade |
| Esforço estimado | S — fatiamento direto de pacote CC0 + 2 compostos |
| Estado no repo hoje | ausente — HUD é texto puro sem camada sonora (síntese §0.2/§7) **[EV local]** |

## 1. Objetivo e papel no jogo

A interface diz onde o foco está e se a ação foi aceita: clique de confirmação, foco por seta/gamepad (com timbre distinto do clique), retorno/voltar, erro surdo e compra concluída (moedas na mão — reusa 142). Liga à navegação por eventos do HUD (síntese §7: foco por setas/`auto_directional_navigation`, widgets `bevy_ui_widgets` **[EV]**) e às regras do GDD §12.4 (nenhum estado só por cor; remapeamento livre) **[EV]**. Sem isto, navegação por teclado/gamepad é muda e o erro de compra é só um número tremendo. Fallback greybox: foco visual reforçado (forma+borda), UI muda.

## 2. Direção

- **Timbre:** clique seco e curto de botão físico; foco = toque mais leve/agudo que o clique (hierarquia por intensidade, não por “efeito sci-fi”).
- **LOCKS:** erro surdo é **o mesmo arquivo** de 144/S5 (um erro só no jogo inteiro); compra reutiliza o timbre de Ouro de 142 (um som p/ Ouro).
- **EXCLUDES:** packs sci-fi de interface (síntese §5.1 **[EV]**), blip de terminal, swoosh de menu de console, “pop” de balão.

## 3. Entregáveis (lista fechada)

| # | Arquivo (proposto) | Duração alvo | Tipo |
|---|---|---|---|
| 1 | `ui_clique.ogg` | 0,05–0,12 s | one-shot mono |
| 2 | `ui_foco.ogg` | 0,04–0,10 s | one-shot mono (gamepad/setas) |
| 3 | `ui_volta.ogg` | 0,06–0,15 s | one-shot mono (retorno/cancelar válido) |
| 4 | `ui_erro_surdo.ogg` | = 144/S5 (reuso) | mono — **sem arquivo novo** |
| 5 | `ui_compra.ogg` | = 142 timbre Ouro (reuso) | mono — **sem arquivo novo** |
| 6 | `ui_abrir_painel.ogg` | 0,10–0,20 s | one-shot mono (modal/mapa, opcional P1) |

Total: 4 arquivos novos + 2 reusos referenciados.

## 4. Especificações técnicas

- **Formato:** OGG Vorbis mono 96–128 kbps (síntese §5); `.ogg` padrão do `AudioLoader` 0.20.1 **[EV]** https://docs.rs/bevy_audio/0.20.1/bevy_audio/struct.AudioLoader.html .
- **Loop:** nenhum. **Duração:** §3 — UI curta p/ não mascarar navegação rápida por gamepad.
- **Loudness:** pico ≤ −1 dBTP; foco propositalmente abaixo do clique (hierarquia), sem normalizar tudo ao pico.
- **Latência percebida:** arquivo curto + sem fade longo de edição (ataque preservado) — mixagem/latência = `audio-design`.
- **Legenda:** UI sonora **não** gera legenda de gameplay (é chrome); gera apenas corroboração visual do foco (borda+forma) e do erro (mensagem curta) — regra do GDD §12.4 **[EV]**.

## 5. Caminho de produção

1. **Kenney Interface Sounds [EV]:** 100 assets CC0, tags `interface/click/button` — https://kenney.nl/assets/interface-sounds . Fatiar clique/foco/volta por escuta; descartar variantes sci-fi da seleção.
2. Erro surdo e compra: **não** criar — referenciar 144/S5 e 142 no manifesto (uma fonte, um hash).
3. Se o pacote soar “de menu de celular”, gravar clique físico de botão (microfone próximo, cessão FOSS) **[NV decisão pós-escuta]**.
4. Greybox: foco visual sem som até o pool passar. BBC fora.

## 6. Licença e proveniência (ação obrigatória)

- Kenney Interface Sounds: CC0 na página reaberta **[EV]**; suporte confirma CC0 sem atribuição obrigatória https://kenney.nl/support .
- Fatiamento = edição declarada por arquivo (140) com hash do derivado; reusos 144/142 referenciam o ID dono (sem cópia divergente).
- Nenhum item Freesound citado p/ UI nesta onda **[NV item]** — se um clique vier de lá, badge na página antes do download.
- 99Sounds/Sonniss: referência apenas (140 §6) **[EV]**.

## 7. Acessibilidade e localização

- Foco distinguível **sem** som: borda+forma+escala, nunca só cor (WCAG 2.2 — síntese §7.3 **[EV]**); o som de foco é redundância p/ navegação gamepad.
- Escala 200% (`RemSize`) não altera os arquivos — apenas o HUD visual; sons de UI permanecem os mesmos.
- Erro de compra também é texto (“sem Ouro/Materiais” junto ao painel, GDD §12.3 **[EV]**) — desligar o áudio não apaga a recusa.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Clique ≠ foco ≠ volta distinguíveis em teste cego a volume de jogo.
- [ ] Erro de UI é bit-idêntico ao de 144/S5 (mesmo hash referenciado, sem duplicata).
- [ ] Compra soa como Ouro de 142 (mesmo hash), sem jingle novo.
- [ ] Nenhum som sci-fi na seleção final (revisão de escuta registrada).
- [ ] Mono, −1 dBTP, durações §3; manifesto completo.

## 9. Riscos, alternativas e pendências [NV]

- Pacote Kenney pode conter cliques “eletrônicos” modernos demais p/ a direção materialista — curadoria por escuta, gravação própria como fallback **[NV seleção]**.
- Latência de disparo em gamepad é spike de `audio-design`/Bevy 0.20.1 **[NV]** — este briefing fixa os arquivos, não o pipeline de eventos.
