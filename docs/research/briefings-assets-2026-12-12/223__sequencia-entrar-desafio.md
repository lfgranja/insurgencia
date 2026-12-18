# 223 — Sequência “entrar no desafio” (Insurgência, 2026-12-12)

> Premissa (220–239): Bevy 0.20.1 **sem playback de vídeo** **[EV]**
> https://docs.rs/bevy/0.20.1/bevy/ · https://docs.rs/crate/bevy/0.20.1/features
> (`mp4` = áudio AAC). Sequências = câmeras in-engine por evento da sim, **um
> sistema só**, puláveis, reduzir-movimento; externo de captura (220).
> `bevy_cutscene 0.1.0` ∝ `bevy ^0.19` **[EV]**
> https://crates.io/api/v1/crates/bevy_cutscene/0.1.0/dependencies — 0.20.1 **[NV]**.
> GDD §12.5 (onboarding fazendo): a 1ª ilha é a aula; dica F ≤1 s a 2 m da
> alavanca; nenhum tutorial >3 linhas nos 1ºs 2 min. §5.4: narrativa ambiental.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 223__sequencia-entrar-desafio |
| Asset (pt-BR) | Sequência curta de entrada no Desafio de Ilha (genérica, instanciada por ilha) |
| Categoria | vídeo |
| Onda de criação | bloco 220 |
| Prioridade | P1 (P0 como molde do sistema junto com 221) |
| Depende de (IDs) | 221 (sistema único), prompt contextual F (010–024), props de desafio 040–051 |
| Bloqueia (IDs) | 220 (clipe de sistema), 224 (irmã sincronia usa o mesmo molde) |
| Impacto no jogador | legibilidade de gameplay (o que abriu/onde olhar agora) |
| Esforço estimado | M — molde único + âncoras por tipo de desafio (alavanca/placa/coletar) |
| Estado no repo hoje | ausente — transição é só HUD de texto/polling no cliente procedural |

## 1. Objetivo e papel no jogo

Confirmar, em segundos, que o desafio **começou** e para onde olhar — sem texto
de tutorial (GDD §12.5). É a “respiração” entre chegar e agir.

- **Gatilho (evento/comando da sim):** desafio aceito/resolvido no espelho —
  instâncias propostas `[NV API]`: 3ª alavanca correta (`sinalizar_alavanca`,
  janela 240t, síntese §3.4/AGENTS) **ou** 3+/3 sincronia (ver 224) **ou**
  início de canalização de coleta. Nunca por tempo decorrido.
- **Plano(s):** A (0–1,2 s) câmera sai do avatar p/ o objeto do desafio
  (alavanca−35°→+35° trava / cancela / totem); B (1,2–3 s) volta ao avatar já
  com o novo estado legível (entalhe I/II/III, segmentos da placa). 1 take, sem corte seco.
- **Duração-alvo:** **3 s (2–4 s)** — proposição de arte; a sim não espera a câmera.
- **Captions de evento do log:** `[desafio — alavanca 3 de 3]`,
  `[desafio — sincronia aceita]` (síntese §5.2), 1 linha, ≤3 linhas totais
  (critério §12.5); prompt F some após 1º acerto.
- **Fallback:** pular/reduzir-movimento = caption + prompt F fixos, zero câmera.
  Se ausente: HUD muda de estado sem confirmação visual — legível, menos claro.

## 2. Direção (visual/sonora/de conteúdo)

Mesma luz/paleta da ilha (222); leitura por **forma** (ângulo da alavanca,
segmentos da placa, altura da pilha do totem), cor apenas redundante.
**LOCKS:** objeto entre 2–8 m legível a 1080p; grupo/ambiente, sem isolar herói.
**EXCLUDES:** texto longo, seta mágica/portal, aura, zoom dramático heroico,
marca real. Som diegético do mecanismo (clique/tríade §5.1 síntese), sem sting.

## 3. Entregáveis (lista fechada)

1. Molde `seq_entrar_template` (A→B, 3 s, pular/reduzir embutidos).
2. Instância `seq_entrar_alavancas` (Montanha; alvo = alavanca acionada).
3. Instância `seq_entrar_sincronia` (Central; alvo = cancela — detalhe em 224).
4. Instância `seq_entrar_coleta` (totem; alvo = pilha que sobe).
5. Captions-modelo das 3 + captura 220 de cada (horizontal+vertical).

## 4. Especificações técnicas

- Âncoras lidas do espelho local (posição/estado do objeto), keyframes de
  `Transform` no cliente; apresentação fora do hash **[NV nomes até 221]**.
- Sem loader/vídeo na 0.20.1 **[EV]** https://docs.rs/crate/bevy/0.20.1/features ;
  stills `Screenshot::primary_window()` **[EV]**
  https://docs.rs/bevy_render/0.20.1/bevy_render/view/window/screenshot/struct.Screenshot.html
- Janela mecânica intocada: alavanca 240t/erro 60t, sincronia 150t=5 s
  (síntese §§3.4/7.3) — câmera nunca estende prazo (GDD §12.4).
- Constantes vêm de `origin/dev` (síntese §0.1) → reconciliar âncora antes do final.

## 5. Caminho de produção

1. Implementar molde no sistema de 221 c/ âncoras greybox das alavancas/placas.
2. Ligar aos eventos do espelho (3 instâncias); testar pular no meio do take.
3. Revisar legibilidade a 1080p/360p e com daltonismo (forma+número).
4. Capturar via 220. Greybox = cubos atuais; final = props 040–051.

## 6. Licença e proveniência (ação obrigatória)

Molde/câmera próprios; cena como 220 §6 — manifesto §11.1 da síntese + snapshot
datado por asset visível; SA/NC/ND/QAL-pacote fora (§0.4 síntese).

## 7. Acessibilidade e localização

WCAG 2.2 SC 1.2.2 **[EV]** EN https://www.w3.org/TR/WCAG22/#captions-prerecorded ·
PT-BR https://www.w3.org/Translations/WCAG22-pt-BR/ · FR
https://www.w3.org/Translations/WCAG22-fr/ (sons não-fala legendados).
Pré-requisito §12.5: dica F ≤1 s a 2 m, sem vídeo/texto >3 linhas nos 1ºs 2 min —
esta sequência **não** ensina controle, só confirma estado. Estados distinguíveis
sem cor (número 1/3, 2/3, 3/3 + forma) c/ filtro de daltonismo ativo (GDD §12.4).

## 8. QA — critérios de aceitação (checáveis)

- [ ] 3 instâncias 2–4 s, puláveis em ≤1 input, retorno ao avatar sem salto de posição.
- [ ] Estado novo legível sem áudio e com filtro daltonismo (forma+número).
- [ ] Prompt F aparece ≤1 s a 2 m e some após 1º acerto (critério GDD §12.5).
- [ ] Nenhum prazo mecânico alterado pela câmera (240t/150t intactos).
- [ ] Captions do log conferem com evento a evento nas 3 instâncias.

## 9. Riscos, alternativas e pendências [NV]

- Eventos do espelho ainda não nomeados **[NV]** → 221 fixa o contrato; até lá,
  gatilho derivado de diff de estado (alavanca/placa/totem).
- Objeto-assinatura final atrasar → instância greybox marcada no manifesto.
- Risco de virar “cutscene a cada interação” → 1× por mudança de estado, nunca
  por repetição do mesmo gesto (decisão de arte a validar em playtest).
