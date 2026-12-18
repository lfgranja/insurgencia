# 153 — Ambiente (loop) da Cidade

## Cabeçalho obrigatório

| Campo | Valor |
|---|---|
| ID / arquivo | 153__ambiente-loop-cidade |
| Asset (pt-BR) | Bed ambiente da Cidade (Ilhas da Ação Direta, Rota Central) |
| Categoria | áudio |
| Onda de criação | bloco 140–157 (áudio) |
| Prioridade | P0 |
| Depende de | 151 (murmúrio pt-BR como camada 2), 157 |
| Bloqueia | 156 (linhas da Cidade), leitura do clique das placas de sincronia |
| Impacto no jogador | identidade da rota · legibilidade dos eventos sonoros da ilha |
| Esforço estimado | M — curadoria CC0 de rua; camada vocal depende de 151 |
| Estado no repo hoje | ausente |

## 1. Objetivo e papel no jogo

Room tone urbano da Cidade: multidão abafada e ruído de rua distante, conforme
GDD §13.3 (a voz inteligível é o alto-falante de 151, aqui só a massa sonora).
O bed deixa os cliques das placas ao sincronizar (evento de 156) legíveis por
contraste. Ausente: ilha "muda" e sem referência de escala. Fallback greybox:
room tone urbano CC0 estrangeiro provisório — nunca como camada vocal final.

## 2. Direção

Cinza-concreto/ocre/faixa vermelha (§13.3 [HIPÓTESE]) em som: rua real, tráfego
distante abafado, multidão sem palavras distinguíveis na camada 1. Máx. **2
camadas**: camada 1 = rua/multidão abafada; camada 2 = murmúrio pt-BR de 151
(a 45–60 s, sob a camada 1), opcional até 151 existir.
LOCKS: nenhum idioma inteligível na camada 1; nenhum sino/relógio como
assinatura; propaganda só via alto-falante (151/156).
EXCLUDES: sirenes no bed (quebra a leitura de eventos), música de rua,
marcas sonoras reconhecíveis (jingles), vozes de times de futebol reais.

## 3. Entregáveis (lista fechada)

| Arquivo | Conteúdo | Duração |
|---|---|---|
| `ambiente_cidade_dia.ogg` | camada 1+2 (rua + murmúrio se 151 pronto) loop | 45–60 s |
| `ambiente_cidade_dia_camada1_rua.ogg` | stem rua/multidão abafada | 45–60 s |
| `ambiente_cidade_dia_camada2_murmuro.ogg` | stem = saída de 151 (murmúrio Delta reaproveitado é **proibido** — gravar tomada própria de rua) | 45–60 s |
| `ambiente_cidade_noite.ogg` | variante noite: rua esparsa + vento entre prédios | 45–60 s |
| `ambiente_cidade_noite_camada1_rua.ogg` | stem noite camada 1 | 45–60 s |
| `ambiente_cidade_noite_camada2_eco.ogg` | stem noite camada 2 (eco/vento urbano) | 45–60 s |

Manhã/dia = P0; noite = P2 (síntese §5.1), só com gatilho no cliente.

## 4. Especificações técnicas

- **OGG Vorbis estéreo 128–160 kbps**, loop 45–60 s, pico ≤ −1 dBTP (síntese §5).
- Curadoria: itens CC0 de ambiência urbana/multidão no Freesound — a FAQ exige
  conferir a licença **por som** entre CC0/CC BY/CC BY-NC e confirma que o CC0
  permite uso comercial sem pedir permissão [EV] https://freesound.org/help/faq/
- Cada item candidato final só entra após selo CC0/CC BY verificado na página
  do item (snapshot datado) — nenhum item urbano específico foi verificado
  item a item nesta onda **[NV itens]**; não citar busca como licença.
- Medição: 157 (`ebur128`/`loudnorm`) [EV] https://ffmpeg.org/ffmpeg-filters.html

## 5. Caminho de produção

1. Curadoria CC0/CC BY de "city ambience/crowd distant" (filtrar: sem fala
   inteligível na camada 1, sem sirene).
2. Manifesto antes da cópia; snapshot de licença; master WAV fora do pacote.
3. Edição: trecho 45–60 s sem evento pontual (buzina, grito), costura de loop,
   separação de stems; camada 2 entra só de 151 (gravada pt-BR).
4. Noite (P2): trecho esparso próprio, não manhã filtrada.
5. Greybox: CC0 urbano provisório até 151 — marcado `estado: greybox`.

## 6. Licença e proveniência (ação obrigatória)

- CC0 preferencial; CC BY com crédito exato; **CC BY-NC fora** (síntese §5).
- Manifesto §11.1 por arquivo + `LICENSES/`; camada 2 de 151 carrega a cessão
  de 151 (não duplicar sem termo).
- [NV] Todos os itens urbanos concretos até a curadoria — nenhum nome de item
  é prometido neste briefing.

## 7. Acessibilidade e localização

- Bed sem informação de gameplay; eventos da ilha têm legenda própria (156).
- Camada pt-BR (151) não é informação obrigatória enquanto for murmúrio:
  legenda genérica `[multidão ao fundo]` apenas se o bed for audível como tal.

## 8. QA — critérios de aceitação

- [ ] Loop 45–60 s sem costura/evento pontual audível em 3 repetições.
- [ ] Clique de placa (156) inteligível sobre o bed no volume do barramento.
- [ ] Nenhuma fala inteligível na camada 1 (audição cega, 2 revisores).
- [ ] TPK ≤ −1 dBTP; manifesto + licenças arquivados (157 para medição).

## 9. Riscos, alternativas e pendências [NV]

- Multidão CC0 quase sempre estrangeira e com falas: filtrar agressivamente;
  se a camada 1 vazar idioma, regrava-se rua pt-BR com o mesmo plano/custo de
  risco de 151 [NV valor] ou usa-se só ruído de rua sem vozes.
- Dependência de 151 para a camada 2: sem 151, a Cidade-P0 é só camada 1 —
  decisão aceitável, registrar no manifesto como `camada2: planejada`.
